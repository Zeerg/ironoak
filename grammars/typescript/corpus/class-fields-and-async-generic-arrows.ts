class ComputedFields {
  private readonly [INSTANCE_METADATA_SYMBOL]: InstanceMetadataStore = {};
  [INSTANCE_ID_SYMBOL]: string;
  [keys.optional]?: Item;
  [key]?: Item = value;
  [key] = value;
  @Field() protected [key]: Item;
  @Field() protected [key]: Item = value;
  @Field() protected [key]?: Item;
  @Field() protected [key]?: Item = value;
  @Field() protected [key] = value;
  declare readonly [key]: Item;
  [keys.prefix + suffix]: Item;
}
class ContextualFields {
  readonly type: string;
  of: Item = value;
  from?: Item;
  meta?: Item = value;
  type = value;
  @Field() public of: Item;
  @Field() public from: Item = value;
  @Field() public meta?: Item;
  @Field() public type?: Item = value;
  @Field() public of = value;
  declare readonly from: Item;
}
class ExistingMembers {
  field: Item;
  optional?: Item = value;
  @Field() public decorated?: Item = value;
  async?: boolean = true;
  void?: Item = value;
  switch?: Item = value;
  get: Item;
  set = value;
  override: Item;
  keyof: Item;
  method(value: Item): Item { return value; }
  get state(): Item { return value; }
  set state(value: Item) { record(value); }
  @Field() [keys.method](value: Item): Item { return value; }
}
const ordinary = <T>(value: T): T => value;
const nongeneric = async (value: Item): Promise<Item> => value;
const asyncGeneric = async <T>(value: T): Promise<T> => value;
const asyncInferred = async <T>(value: T) => value;
const asyncBlock = async <TRequest, TResponse>(req: TRequest, res: TResponse, next: () => void): Promise<TResponse> => { return res; };
const asyncTrailing = async <T extends Item = Item,>(value: T,): Promise<T> => value;
consume(async <T>(value: T): Promise<T> => value);
async <T>(value: T) => value;
