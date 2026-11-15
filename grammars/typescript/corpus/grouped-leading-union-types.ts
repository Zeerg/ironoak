type Single = (| Solo);
type Multiple = (| First | Second | Third);
type MemberIntersection = (| Left & Middle | Right);
type OuterIntersection = Base & (| Header | Uri | Media | Custom);
type ArrayChoice = (| ArrayLeft | ArrayRight)[];
type IndexedChoice = (| IndexedLeft | IndexedRight)[Key];
type GenericChoice = Box<(| GenericLeft | GenericRight), Other>;
type GroupedKeys = keyof (| KeyLeft | KeyRight);
type TupleChoice = [(| TupleLeft | TupleRight), (| OptionalLeft | OptionalRight)?, ...(| RestLeft | RestRight)[]];
type DefaultChoice<T = (| DefaultLeft | DefaultRight)> = T;
type ConstrainedChoice<T extends (| BoundLeft | BoundRight) = (| BoundDefault)> = T;
function accept(value: (| ParameterLeft | ParameterRight)): (| ReturnLeft | ReturnRight) { return value; }
const map = (value: (| ArrowLeft | ArrowRight)): (| ArrowResult | ArrowFallback) => value;
class Holder { field: (| FieldLeft | FieldRight); method(value: (| MethodLeft | MethodRight)): (| MethodResult | MethodFallback) { return value; } }
type Callback = (value: (| FunctionLeft | FunctionRight)) => (| FunctionResult | FunctionFallback);
const checked = value satisfies (| SatisfiedLeft | SatisfiedRight);
type Commented = (/* open */ | /* first */ CommentLeft /* gap */ | /* second */ CommentRight);
type Nested = (| (| NestedLeft | NestedRight) | Tail);
type OldGrouped = (OldLeft | OldRight) & (OldBase & OldExtra);
type OldLeading = | OldFirst | OldSecond;
