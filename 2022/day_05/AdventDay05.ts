import { AdventDay } from '../core/AdventDay.ts';

export class AdventDay05 extends AdventDay {
    private rerangedCrateStacks: { [key: string]: string[] };
    private rerangedCrateStacksInOrder: { [key: string]: string[] };

    constructor() {
        super(5);

        const labelRow = this.input.findIndex((line) => /^\s*\d+(?:\s+\d+)*\s*$/.test(line));
        if (labelRow < 0) {
            throw new Error('Day 5 needs the crate drawing above the move instructions.');
        }

        this.rerangedCrateStacks = {};
        this.rerangedCrateStacksInOrder = {};
        const crateRows = this.input.slice(0, labelRow).reverse();
        for (const label of this.input[labelRow].matchAll(/\d+/g)) {
            const stack = crateRows.map((row) => row[label.index!]).filter((crate) => /[A-Z]/.test(crate ?? ''));
            this.rerangedCrateStacks[label[0]] = stack;
            this.rerangedCrateStacksInOrder[label[0]] = [...stack];
        }

        for (const line of this.input.slice(labelRow + 1)) {
            if (line.startsWith('move ')) {
                this.rerangeCrates(line);
                this.rerangeCratesInOrder(line);
            }
        }
    }

    override part01(): void {
        console.log(
            Object.values(this.rerangedCrateStacks)
                .map((stack) => stack[stack.length - 1])
                .join(''),
        );
    }

    override part02(): void {
        console.log(
            Object.values(this.rerangedCrateStacksInOrder)
                .map((stack) => stack[stack.length - 1])
                .join(''),
        );
    }

    private rerangeCrates(line: string) {
        const [crateNumber, fromStack, toStack] = line
            .replace('move ', '')
            .replace(' from', '')
            .replace(' to', '')
            .split(' ');

        for (let i = 0; i < +crateNumber; i++) {
            this.rerangedCrateStacks[toStack].push(this.rerangedCrateStacks[fromStack].pop()!);
        }
    }

    private rerangeCratesInOrder(line: string) {
        const [crateNumber, fromStack, toStack] = line
            .replace('move ', '')
            .replace(' from', '')
            .replace(' to', '')
            .split(' ');

        const cratesToMove = [];
        for (let i = 0; i < +crateNumber; i++) {
            cratesToMove.push(this.rerangedCrateStacksInOrder[fromStack].pop()!);
        }

        this.rerangedCrateStacksInOrder[toStack].push(...cratesToMove.reverse());
    }
}
