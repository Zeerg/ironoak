function dispatch(kind: number): number {
    if (kind) return 1; else throw kind;
}

function nearest(first: number, second: number): number {
    if (first) if (second) return 1; else return 2;
    return 3;
}

function loopBranch(items: number[]): number {
    for (let item of items) if (item) continueWork(); else finishWork();
    for (let index = 0; index < items.length; index++) continueWork();
    while (items.length) if (items[0]) return 4; else items.pop();
    return 0;
}

function nestedLoop(flag: number): number {
    if (flag) while (flag) if (flag) return 5; else flag--;
    else return 6;
    return 0;
}

function continueWork(): void { }
function finishWork(): void { }
