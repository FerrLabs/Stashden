import type { Message } from './message';

type Namespaced<Prefix extends string, Messages> = {
  readonly [Leaf in keyof Messages & string as `${Prefix}.${Leaf}`]: Messages[Leaf];
};

export function namespace<Prefix extends string, const Messages extends Record<string, Message>>(
  prefix: Prefix,
  messages: Messages,
): Namespaced<Prefix, Messages> {
  return Object.fromEntries(
    Object.entries(messages).map(([leaf, message]) => [`${prefix}.${leaf}`, message]),
  ) as Namespaced<Prefix, Messages>;
}
