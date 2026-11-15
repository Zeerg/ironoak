import get from 'reader';
import * as set from 'writer';

class Adapter {
  get isParserRegistered(): boolean { return true; }
  set isParserRegistered(value: boolean) { record(value); }
  get current() { return state; }
  set current(value) { state = value; }
  public static get ready(): boolean { return true; }
  public static set ready(value: boolean) { record(value); }
  @tracked get tracked(): number { return state; }
  @tracked set tracked(value: number) { state = value; }
  set options({ token }: Options) { record(token); }
  set entries([first]: Item[]) { record(first); }
  set fallback(value: number = 0) { state = value; }
  set trailing(value: number,) { state = value; }
  set defaultTrailing(value = 0,) { state = value; }
  get get(): number { return state; }
  set set(value: number) { state = value; }
}

class OrdinaryNames {
  get(): number { return state; }
  set(value: number) { state = value; }
  async getAsync() { return get; }
  @tracked async get(value: number) { return value; }
  set<T>(value: T): T { return value; }
}

class Fields {
  get: number = 1;
  set = 2;
}

const names = { get, set };
const values = { get: 1, set: 2 };
const methods = { get() { return get; }, set(value) { return value; } };
const direct = get => get;
const grouped = (set) => set;
const typed = (get: number) => get;
const defaults = (get = 0) => get;
const rest = (...set) => set;
const calls = [names.get, names.set, get(), set()];
const getterFunction = function get(value) { return value; };
const setterFunction = function set(value) { return value; };
const Context = class get { get value(): number { return state; } };
function localNames(get: number, set: number) { return get + set; }
function locals() { const get = 1; const set = 2; return get + set; }
interface NamedMethods { get(): number; set(value: number): void; }
export { get, set };
