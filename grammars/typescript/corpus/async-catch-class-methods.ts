class PlainCatch { async catch() {} }
class PublicCatch { public async catch(value) { return value; } }
class PrivateCatch { private async catch(value: Item): Promise<Item> { return value; } }
class ProtectedCatch { protected async catch(value: Item = fallback): Item { return value; } }
class StaticCatch { static async catch(value?: Item): Promise<Item> { return value; } }
class ModifiedCatch { public static override async catch(...values: Item[]): Promise<Item[]> { return values; } }
class ObjectCatch { async catch({value}: Box<Item>) { return value; } }
class ArrayCatch { async catch([first]: Item[]) { return first; } }
class DefaultCatch { async catch({value = fallback} = {}) { return value; } }
class TrailingCatch { async catch(value: Item, count?: number,): Item | Result { return value; } }
class RestCatch { async catch(value: Item, ...rest: Item[]): Item[] { return rest; } }
class GuardCatch { async catch(value: unknown): value is Item { return true; } }
class AssertCatch { async catch(value: unknown): asserts value is Item {} }
class PresentCatch { async catch(value: unknown): asserts value {} }
class BodyCatch { async catch(value: Item): Promise<Item> { const result = await load(value); if (ready) { return result; } else { throw failure; } } }
const CatchExpression = class { async catch(value: Item): Item { return value; } };
const NamedCatchExpression = class CatchLocal extends Base { protected async catch({value}: Box<Item>, [first]: Item[], ...rest: Item[]) { return first; } };
class OrdinaryCatchControl { catch(value: Item): Item { return value; } }
class AsyncIdentifierControl { async load(value: Item): Item { return value; } }
const objectCatchControl = { async catch(value: Item): Item { return value; } };
