import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Disclosure } from '../src/app/layout/disclosure.ts';

const inside = new EventTarget();
const outside = new EventTarget();

function disclosure(): { choices: Disclosure; refocused: () => number } {
  let refocused = 0;
  const choices = new Disclosure(
    (target) => target === inside,
    () => {
      refocused += 1;
    },
  );
  return { choices, refocused: () => refocused };
}

test('toggling opens then closes without moving focus', () => {
  const { choices, refocused } = disclosure();
  assert.equal(choices.open(), false);
  choices.toggle();
  assert.equal(choices.open(), true);
  choices.toggle();
  assert.equal(choices.open(), false);
  assert.equal(refocused(), 0);
});

test('dismissing an open disclosure closes it and returns focus once', () => {
  const { choices, refocused } = disclosure();
  choices.toggle();
  choices.dismiss();
  assert.equal(choices.open(), false);
  assert.equal(refocused(), 1);
});

test('dismissing a closed disclosure leaves focus where it is', () => {
  const { choices, refocused } = disclosure();
  choices.dismiss();
  assert.equal(choices.open(), false);
  assert.equal(refocused(), 0);
});

test('a target outside closes it without moving focus', () => {
  const { choices, refocused } = disclosure();
  choices.toggle();
  choices.closeUnlessInside(outside);
  assert.equal(choices.open(), false);
  assert.equal(refocused(), 0);
});

test('a target inside, or no target at all, keeps it open', () => {
  const { choices } = disclosure();
  choices.toggle();
  choices.closeUnlessInside(inside);
  assert.equal(choices.open(), true);
  choices.closeUnlessInside(null);
  assert.equal(choices.open(), true);
});
