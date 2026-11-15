const initialized = request as unknown as TRequest;
request as unknown as StatementRequest;
const grouped = (request as unknown as GroupedRequest);
const member = (request as unknown as MemberRequest).raw;
const equal = ready === request as unknown as EqualRequest;
ready === request as unknown as StatementEqualRequest;
const logical = ready && request as unknown as LogicalRequest;
const fallback = ready || request as unknown as FallbackRequest;
const callback = request => request as unknown as CallbackRequest;
const generic = request as unknown as api.Box<Item>[];
const object = request as unknown as { raw: Item; };
const constant = 0 as const as number;
function resolve(request: unknown) { return request as unknown as ReturnedRequest; }
const triple = request as unknown as MiddleRequest as FinalRequest;
this.securityHook?.(request as unknown as TRequest, reply.raw);
