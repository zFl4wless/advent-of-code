import { Monkey } from './monkey.ts';

export function parseMonkeys(input: string[]): Monkey[] {
    return input
        .join('\n')
        .trim()
        .split(/\n[ \t]*\n/)
        .map((block, index) => {
            const [header, items, operation, test, whenTrue, whenFalse] = block.split('\n').map((line) => line.trim());
            const startingItems = /^Starting items:\s*(\d+(?:,\s*\d+)*)?$/.exec(items);
            const formula = /^Operation: new = old ([+*]) (old|\d+)$/.exec(operation);
            const divisor = /^Test: divisible by ([1-9]\d*)$/.exec(test);
            const trueTarget = /^If true: throw to monkey (\d+)$/.exec(whenTrue);
            const falseTarget = /^If false: throw to monkey (\d+)$/.exec(whenFalse);
            if (header !== `Monkey ${index}:` || !startingItems || !formula || !divisor || !trueTarget || !falseTarget) {
                throw new Error(`Invalid input for monkey ${index}.`);
            }

            const [, operator, operand] = formula;
            const testDivisor = Number(divisor[1]);
            return {
                startingItems: startingItems[1] ? startingItems[1].split(',').map(Number) : [],
                operation: (old: number) => {
                    const value = operand === 'old' ? old : Number(operand);
                    return operator === '*' ? old * value : old + value;
                },
                test: (worryLevel: number) => worryLevel % testDivisor === 0,
                testDivisor,
                throwToMonkeyIfTrue: Number(trueTarget[1]),
                throwToMonkeyIfFalse: Number(falseTarget[1]),
            };
        });
}
