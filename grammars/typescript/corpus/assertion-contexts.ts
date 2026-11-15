class Container<TInstance> {
    declare protected readonly instance: TInstance;
}

class InjectContext {
    resolve(value: number): number {
        return value;
    }
}

const context = new InjectContext();
const resolved = context.resolve(1);
const compared = resolved < 2;
