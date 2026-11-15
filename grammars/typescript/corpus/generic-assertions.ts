interface Injector<T> {}

const ordinary = value as Injector<Result>;
const compared = value < limit;

function resolve(value: unknown): Injector<Result> {
    return value as Injector<Result>;
}

const parenthesized = (value as Injector<Result>);
const parenthesizedComparison = (value < limit);
const frameworkType = adapter?.type;
