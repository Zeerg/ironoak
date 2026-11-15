class Server {
  listen({ halfClosed = true } = {}): void {}
}

class Injector {
  resolve({ token }: InstanceWrapper<T>): void {}
}

const pluginName = Symbol.for('plugin-meta');
