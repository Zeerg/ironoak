export declare class Kafka { constructor(config: KafkaConfig); producer(config?: ProducerConfig): Producer; consumer(config: ConsumerConfig): Consumer; admin(config?: AdminConfig): Admin; logger(): Logger; }
declare class Empty {}
declare abstract class Base<T> extends Parent<T> implements Port<T> { abstract use(value: T): T; }

type AuthenticationProviderArgs = { saslAuthenticate: <ParseResult>(args: SaslAuthenticateArgs<ParseResult>,) => Promise<ParseResult | void>; };
type Constrained = <T extends Base, U = T>(value: T, fallback?: U,) => U;
type EmptyGeneric = <T,>() => T;
type RestGeneric = <T>(...values: T[]) => T;
type NestedGeneric = <T>(callback: <U>(value: U) => U) => T;
type GenericArray = (<T>(value: T) => T)[];
interface GenericFactory { create: <T>(keyof: T) => api.Box<T>; }
let transform: <T>(value: T) => T = handler;

class Existing { constructor(config: KafkaConfig); constructor(config: KafkaConfig) {} producer(config?: ProducerConfig): Producer; method<T>(value: T): T; method<T>(value: T): T { return value; } }
function identity<T>(value: T): T { return value; }
type OldFunction = (value: Item) => void;
type OldTrailingFunction = (value: Item,) => void;
function trailingIdentity<T,>(value: T,): T { return value; }
class TrailingSignatures<T,> { constructor(config: T,); method<U,>(value: U,): U; }
type Keys<T> = keyof T;
type QualifiedKey = api.keyof;
const oldArrow = <T>(value: T): T => value;
const arrayArrow = ([first, , second,]) => first;
const items = [first, { value }, ...rest];
const ratio = total / count / 2;
const anchored = /^ready$/.test(value);
