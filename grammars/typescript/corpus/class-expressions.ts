const named = class TestModule {};
register(class CallModule {});
const provider = { useClass: class TestClass {} };
const grouped = (class GroupedModule {});
(class StatementModule {});
const anonymous = class {};
class DeclarationModule {}
const withMember = class MemberModule { value(): number { return 1; } };
