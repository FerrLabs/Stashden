import assert from 'node:assert/strict';
import { afterEach, beforeEach, test } from 'node:test';
import { stubBrowser } from './browser.ts';

stubBrowser('en');
const { CHUNK, DownloadCancelled, encodePath, saveBlob, saveStreaming, upload } = await import(
  '../src/app/transfer.ts'
);

type Sent = { method: string; url: string; headers: Record<string, string>; body: unknown };
type Answer = { status: number; text?: string; loaded?: number } | 'error' | 'timeout' | 'abort';
type Handler = (sent: Sent) => Answer;

let sent: Sent[] = [];
let handler: Handler = () => ({ status: 200 });

class FakeXhr {
  status = 0;
  responseText = '';
  upload: { onprogress: ((event: { loaded: number }) => void) | null } = { onprogress: null };
  onload: (() => void) | null = null;
  onerror: (() => void) | null = null;
  ontimeout: (() => void) | null = null;
  onabort: (() => void) | null = null;
  private method = '';
  private url = '';
  private readonly headers: Record<string, string> = {};

  open(method: string, url: string): void {
    this.method = method;
    this.url = url;
  }

  setRequestHeader(name: string, value: string): void {
    this.headers[name] = value;
  }

  send(body: unknown): void {
    const request = { method: this.method, url: this.url, headers: this.headers, body };
    sent.push(request);
    const answer = handler(request);
    if (answer === 'error') {
      this.onerror?.();
    } else if (answer === 'timeout') {
      this.ontimeout?.();
    } else if (answer === 'abort') {
      this.onabort?.();
    } else {
      if (answer.loaded !== undefined) {
        this.upload.onprogress?.({ loaded: answer.loaded });
      }
      this.status = answer.status;
      this.responseText = answer.text ?? '';
      this.onload?.();
    }
  }
}

const realSetTimeout = globalThis.setTimeout;
const waits: number[] = [];

beforeEach(() => {
  sent = [];
  waits.length = 0;
  handler = () => ({ status: 200 });
  Object.defineProperty(globalThis, 'XMLHttpRequest', { value: FakeXhr, configurable: true });
  globalThis.setTimeout = ((run: () => void, ms?: number) => {
    waits.push(ms ?? 0);
    run();
    return 0;
  }) as unknown as typeof setTimeout;
});

afterEach(() => {
  globalThis.setTimeout = realSetTimeout;
});

const link = {
  base: 'https://api.example.test',
  headers: () => ({ Authorization: 'Bearer abc' }),
  fail: async (status: number, text: string) => new Error(`failed ${status} ${text}`),
};

function fileOf(size: number): File {
  return new File([new Uint8Array(size)], 'big.bin');
}

function patches(): string[] {
  return sent
    .filter((request) => request.method === 'PATCH')
    .map((request) => request.headers['Upload-Offset'] ?? '');
}

test('encodePath encodes each segment and drops empty ones', () => {
  assert.equal(encodePath('/a b//c/d?e'), '/a%20b/c/d%3Fe');
  assert.equal(encodePath('///'), '');
  assert.equal(encodePath(''), '');
});

test('a small file goes up in a single authenticated PUT with progress', async () => {
  handler = () => ({ status: 200, loaded: 2 });
  const progress: [number, number][] = [];
  await upload(link, '/docs/a b.txt', fileOf(5), (done, total) => progress.push([done, total]));
  assert.equal(sent.length, 1);
  assert.equal(sent.at(0)?.method, 'PUT');
  assert.equal(sent.at(0)?.url, 'https://api.example.test/v1/files/docs/a%20b.txt');
  assert.equal(sent.at(0)?.headers['Authorization'], 'Bearer abc');
  assert.deepEqual(progress, [
    [2, 5],
    [5, 5],
  ]);
});

test('a file exactly at the chunk size is not chunked', async () => {
  await upload(link, '/a', fileOf(4), undefined, 4);
  assert.deepEqual(
    sent.map((request) => request.method),
    ['PUT'],
  );
});

test('a rejected single upload surfaces the link failure and reports no completion', async () => {
  handler = () => ({ status: 403, text: 'nope' });
  const progress: number[] = [];
  await assert.rejects(
    upload(link, '/a', fileOf(3), (done) => progress.push(done)),
    /failed 403 nope/,
  );
  assert.deepEqual(progress, []);
});

test('a dropped connection on a single upload is an error, not a retry', async () => {
  handler = () => 'error';
  await assert.rejects(upload(link, '/a', fileOf(3)), /./);
  assert.equal(sent.length, 1);
});

function sessionServer(received = 0): Handler {
  return (request) => {
    if (request.method === 'POST' && request.url.endsWith('/v1/uploads')) {
      return { status: 200, text: JSON.stringify({ id: 'u1', received }) };
    }
    if (request.method === 'PATCH') {
      const offset = Number(request.headers['Upload-Offset']);
      const size = (request.body as Blob).size;
      return { status: 200, text: JSON.stringify({ received: offset + size }) };
    }
    return { status: 200, text: JSON.stringify({ received: 0 }) };
  };
}

test('a large file opens a session, sends offset chunks, then finishes', async () => {
  handler = sessionServer();
  const progress: [number, number][] = [];
  await upload(link, '/big', fileOf(10), (done, total) => progress.push([done, total]), 4);
  const calls = sent.map((request) => `${request.method} ${request.url.replace(link.base, '')}`);
  assert.deepEqual(calls, [
    'POST /v1/uploads',
    'PATCH /v1/uploads/u1',
    'PATCH /v1/uploads/u1',
    'PATCH /v1/uploads/u1',
    'POST /v1/uploads/u1/finish',
  ]);
  assert.deepEqual(patches(), ['0', '4', '8']);
  assert.deepEqual(JSON.parse(sent.at(0)?.body as string), { path: '/big', size: 10 });
  assert.equal(sent.at(0)?.headers['Content-Type'], 'application/json');
  assert.deepEqual(progress.at(-1), [10, 10]);
});

test('the session resumes from the offset the server already holds', async () => {
  handler = sessionServer(8);
  await upload(link, '/big', fileOf(10), undefined, 4);
  assert.deepEqual(patches(), ['8']);
});

test('a dropped chunk waits, asks the server where it is, and resumes from there', async () => {
  const base = sessionServer();
  let patchCalls = 0;
  handler = (request) => {
    if (request.method === 'PATCH' && (patchCalls += 1) === 2) {
      return 'error';
    }
    if (request.method === 'GET') {
      return { status: 200, text: JSON.stringify({ received: 4 }) };
    }
    return base(request);
  };
  await upload(link, '/big', fileOf(10), undefined, 4);
  assert.deepEqual(waits, [500]);
  assert.deepEqual(patches(), ['0', '4', '4', '8']);
  assert.ok(
    sent.some((request) => request.method === 'GET' && request.url.endsWith('/v1/uploads/u1')),
  );
});

test('server errors and 409 conflicts are retried, with the wait doubling', async () => {
  const base = sessionServer();
  let failures = 0;
  handler = (request) => {
    if (request.method === 'PATCH' && failures < 3) {
      failures += 1;
      return failures === 1 ? { status: 409 } : { status: 503 };
    }
    if (request.method === 'GET') {
      return { status: 404 };
    }
    return base(request);
  };
  await upload(link, '/big', fileOf(4), undefined, 2);
  assert.deepEqual(waits, [500, 1000, 2000]);
});

test('a successful chunk resets the retry wait', async () => {
  const base = sessionServer();
  let patchCalls = 0;
  handler = (request) => {
    if (request.method === 'PATCH') {
      patchCalls += 1;
      if (patchCalls === 1 || patchCalls === 3) {
        return { status: 500 };
      }
    }
    if (request.method === 'GET') {
      return { status: 404 };
    }
    return base(request);
  };
  await upload(link, '/big', fileOf(4), undefined, 2);
  assert.deepEqual(waits, [500, 500]);
});

test('a failed position lookup keeps the last known offset', async () => {
  const base = sessionServer();
  let failed = false;
  handler = (request) => {
    if (request.method === 'PATCH' && !failed) {
      failed = true;
      return 'timeout';
    }
    if (request.method === 'GET') {
      return 'error';
    }
    return base(request);
  };
  await upload(link, '/big', fileOf(4), undefined, 2);
  assert.deepEqual(patches(), ['0', '0', '2']);
});

test('after too many consecutive failures the upload gives up and cancels the session', async () => {
  const base = sessionServer();
  handler = (request) => {
    if (request.method === 'PATCH') {
      return 'abort';
    }
    if (request.method === 'GET') {
      return { status: 404 };
    }
    return base(request);
  };
  await assert.rejects(upload(link, '/big', fileOf(4), undefined, 2));
  assert.equal(patches().length, 6);
  assert.equal(sent.at(-1)?.method, 'DELETE');
  assert.ok(sent.at(-1)?.url.endsWith('/v1/uploads/u1'));
});

test('a client error on a chunk is not retried and cancels the session', async () => {
  const base = sessionServer();
  handler = (request) =>
    request.method === 'PATCH' ? { status: 413, text: 'too large' } : base(request);
  await assert.rejects(upload(link, '/big', fileOf(4), undefined, 2), /failed 413 too large/);
  assert.deepEqual(waits, []);
  assert.equal(patches().length, 1);
  assert.equal(sent.at(-1)?.method, 'DELETE');
});

test('a failing finish step cancels the session and surfaces the failure', async () => {
  const base = sessionServer();
  handler = (request) =>
    request.url.endsWith('/finish') ? { status: 422, text: 'bad' } : base(request);
  await assert.rejects(upload(link, '/big', fileOf(4), undefined, 2), /failed 422 bad/);
  assert.equal(sent.at(-1)?.method, 'DELETE');
});

test('a failed session open is not followed by a cancel', async () => {
  handler = () => ({ status: 507, text: 'full' });
  await assert.rejects(upload(link, '/big', fileOf(4), undefined, 2), /failed 507 full/);
  assert.equal(sent.length, 1);
});

test('the default chunk size is 8 MiB', () => {
  assert.equal(CHUNK, 8 * 1024 * 1024);
});

type Anchor = { href: string; download: string; clicks: number; click(): void };
const dom = { anchor: null as Anchor | null, created: [] as Blob[], revoked: [] as string[] };

function stubDom(picker?: (options: { suggestedName: string }) => Promise<unknown>): void {
  dom.anchor = null;
  dom.created = [];
  dom.revoked = [];
  Object.defineProperty(globalThis, 'document', {
    configurable: true,
    writable: true,
    value: {
      documentElement: { lang: 'en' },
      createElement: () => {
        const anchor: Anchor = {
          href: '',
          download: '',
          clicks: 0,
          click() {
            anchor.clicks += 1;
          },
        };
        dom.anchor = anchor;
        return anchor;
      },
    },
  });
  Object.defineProperty(URL, 'createObjectURL', {
    configurable: true,
    value: (blob: Blob) => {
      dom.created.push(blob);
      return 'blob:made';
    },
  });
  Object.defineProperty(URL, 'revokeObjectURL', {
    configurable: true,
    value: (href: string) => dom.revoked.push(href),
  });
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    writable: true,
    value: { showSaveFilePicker: picker },
  });
}

test('saveBlob clicks a download link with the file name then releases the object URL', () => {
  stubDom();
  const blob = new Blob(['x']);
  saveBlob(blob, 'out.txt');
  assert.equal(dom.anchor?.href, 'blob:made');
  assert.equal(dom.anchor?.download, 'out.txt');
  assert.equal(dom.anchor?.clicks, 1);
  assert.deepEqual(dom.created, [blob]);
  assert.deepEqual(dom.revoked, ['blob:made']);
});

test('without a file picker the download falls back to a blob save', async () => {
  stubDom();
  await saveStreaming(async () => new Response('hello'), 'hi.txt');
  assert.equal(dom.anchor?.download, 'hi.txt');
  assert.equal(await dom.created.at(0)?.text(), 'hello');
});

function sink() {
  const chunks: string[] = [];
  let aborted = 0;
  const stream = new WritableStream<Uint8Array>({
    write(chunk) {
      chunks.push(new TextDecoder().decode(chunk));
    },
  });
  return {
    chunks,
    aborts: () => aborted,
    target: {
      createWritable: async () =>
        Object.assign(stream, {
          abort: async () => {
            aborted += 1;
          },
        }),
    },
  };
}

test('with a file picker the response body is streamed into the chosen file', async () => {
  const out = sink();
  const names: string[] = [];
  stubDom(async (options) => {
    names.push(options.suggestedName);
    return out.target;
  });
  await saveStreaming(async () => new Response('streamed'), 'a.txt');
  assert.deepEqual(names, ['a.txt']);
  assert.equal(out.chunks.join(''), 'streamed');
  assert.equal(dom.created.length, 0);
});

test('dismissing the save dialog becomes DownloadCancelled and never fetches', async () => {
  let fetched = 0;
  stubDom(async () => {
    throw new DOMException('closed', 'AbortError');
  });
  await assert.rejects(
    saveStreaming(async () => {
      fetched += 1;
      return new Response('x');
    }, 'a.txt'),
    DownloadCancelled,
  );
  assert.equal(fetched, 0);
});

test('other picker failures propagate unchanged', async () => {
  const failure = new DOMException('denied', 'SecurityError');
  stubDom(async () => {
    throw failure;
  });
  await assert.rejects(
    saveStreaming(async () => new Response('x'), 'a.txt'),
    (cause) => cause === failure,
  );
});

test('a failed fetch aborts the half-written file and rethrows', async () => {
  const out = sink();
  stubDom(async () => out.target);
  await assert.rejects(
    saveStreaming(async () => {
      throw new Error('offline');
    }, 'a.txt'),
    /offline/,
  );
  assert.equal(out.aborts(), 1);
});

test('a body-less response is still written through the picker', async () => {
  const out = sink();
  stubDom(async () => out.target);
  const bodyless = { body: null, blob: async () => new Blob(['late']) } as unknown as Response;
  await saveStreaming(async () => bodyless, 'a.txt');
  assert.equal(out.chunks.join(''), 'late');
});
