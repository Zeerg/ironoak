class Injector {
  public async loadInstance<T>(wrapper: T): Promise<T> {
    return wrapper;
  }
}

type VersionedRoute<T> = ((req: T, next: Function) => Function) & {
  version: string;
};

const isRequestMethod = (value: number): value is RequestMethod => value > 0;
