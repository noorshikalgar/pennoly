import { describe, expect, it } from 'vitest';
import { settle, type Paid } from './settle';

/** What each person has paid once the transfers are made. */
function after(people: Paid[]) {
	const paid = new Map(people.map((p) => [p.user, p.paid]));
	for (const t of settle(people)) {
		paid.set(t.from, paid.get(t.from)! + t.amount);
		paid.set(t.to, paid.get(t.to)! - t.amount);
	}
	return [...paid.values()];
}

describe('settle', () => {
	it('has nothing to do for one person or an even split', () => {
		expect(settle([{ user: 'a', paid: 500 }])).toEqual([]);
		expect(settle([{ user: 'a', paid: 500 }, { user: 'b', paid: 500 }])).toEqual([]);
	});

	it('evens out two people', () => {
		expect(settle([{ user: 'asha', paid: 3000000 }, { user: 'meera', paid: 1000000 }])).toEqual([
			{ from: 'meera', to: 'asha', amount: 1000000 }
		]);
	});

	it('includes people who paid nothing', () => {
		const people = [
			{ user: 'a', paid: 9000 },
			{ user: 'b', paid: 0 },
			{ user: 'c', paid: 0 }
		];
		expect(settle(people)).toEqual([
			{ from: 'b', to: 'a', amount: 3000 },
			{ from: 'c', to: 'a', amount: 3000 }
		]);
	});

	it('needs at most n-1 payments and always adds up, to the paisa', () => {
		const people = [
			{ user: 'a', paid: 100001 },
			{ user: 'b', paid: 23333 },
			{ user: 'c', paid: 77777 },
			{ user: 'd', paid: 0 }
		];
		const transfers = settle(people);
		expect(transfers.length).toBeLessThanOrEqual(3);
		const shares = after(people);
		expect(Math.max(...shares) - Math.min(...shares)).toBeLessThanOrEqual(1);
		expect(shares.reduce((s, x) => s + x, 0)).toBe(201111);
		expect(transfers.every((t) => t.amount > 0 && Number.isInteger(t.amount))).toBe(true);
	});
});
