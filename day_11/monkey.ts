export type Monkey = {
    startingItems: number[];
    operation: (worryLevel: number) => number;
    test: (worryLevel: number) => boolean;
    testDivisor: number;
    throwToMonkeyIfTrue: number;
    throwToMonkeyIfFalse: number;
};
