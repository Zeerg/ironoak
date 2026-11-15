const decimal = 1_000_250;
const fraction = 12_000.5;
const lowerHex = 0xdead;
const upperHex = 0XCAFE;
const separatedHex = 0xCA_FE;
const hexValues = [0x0, 0XfF, 0x0_0];
consume(0xA_B);
const template = `hex ${0XAB_CD}`;
const hexProperty = 0x1.toString();
const hexMember = 0x1.foo;
type HexLiteral = 0xCA_FE | -0XfF;
class OptionalFields {
  public scope?: Scope = Scope.DEFAULT;
  @Field() public decorated?: Scope = Scope.DEFAULT;
  protected readonly config?: Config = defaultConfig;
  async?: boolean = true;
  @Field() public async?: boolean = true;
  void?: Scope = Scope.DEFAULT;
  @Field() public switch?: Scope = Scope.DEFAULT;
  optional?: Scope;
  @Field() decoratedOptional?: Scope;
  typed: Scope = Scope.DEFAULT;
  async: boolean;
  declare async: boolean;
}
class MethodSignatures {
  public async listen(port: number | string): Promise<any>;
  public async listen(port: number | string): Promise<any> { return port; }
  async ready();
  @Trace() public async traced(value: Item): Promise<Item>;
  @Trace() public async traced(value: Item): Promise<Item> { return value; }
  async map<T>(value: T): Promise<T>;
  async map<T>(value: T): Promise<T> { return value; }
  @Trace() async generic<T>(value: T): Promise<T>;
  @Trace() async generic<T>(value: T): Promise<T> { return value; }
  async void(value: Item): Promise<Item>;
  async switch(value: Item): Promise<Item>;
  @Trace() async void<T>(value: T): Promise<T>;
  public async switch<T>(value: T): Promise<T>;
  plain(value: Item): Item;
  plain(value: Item): Item { return value; }
  identity<T>(value: T): T;
  identity<T>(value: T): T { return value; }
}
type Compression = { [CompressionTypes.GZIP]: () => any; [CompressionTypes.SNAPPY]?: () => any };
type FinalCompression = { [CompressionTypes.GZIP]: () => any };
type CommaCompression = { [CompressionTypes.GZIP]?: () => any, value: Item };
type NestedCompression = { [codec.CompressionTypes.GZIP]: Item };
interface MixedCompression { [name: string]: Item; [CompressionTypes.GZIP]: Item; [CompressionTypes.SNAPPY]?: Item }
type FinalIndex = { [CompressionTypes.GZIP]: Item; [name: string]: Item };
interface PlainFinal { field?: Scope; final: Item }
type ExistingMembers = { [name: string]: Item; optional?: Scope; plain(value: Item): Item; final(value: Item): Item };
type Mapped = { [K in keyof Source]?: Source[K] };
class ComputedMethod { [keys.route](value: Item): Item { return value; } }
const object = { [keys.route]: 0xCA_FE, [keys.method](value: Item) { return value; } };
