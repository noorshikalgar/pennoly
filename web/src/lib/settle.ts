// Settling shared costs: who pays whom so everyone has paid an even share.

export interface Paid {
	user: string;
	/** What this person paid for the family, in paise. */
	paid: number;
}

export interface Transfer {
	from: string;
	to: string;
	amount: number;
}

/**
 * The fewest payments (a greedy match of the biggest debtor with the
 * biggest creditor, which needs at most n-1) that leave each person
 * having paid the same share. Shares are whole paise; the paise left over
 * after dividing go to the first people in the list, so it always adds up.
 */
export function settle(people: Paid[]): Transfer[] {
	const n = people.length;
	if (n < 2) return [];
	const total = people.reduce((s, p) => s + p.paid, 0);
	const base = Math.floor(total / n);
	let extra = total - base * n;
	const balance = people.map((p) => {
		const share = base + (extra > 0 ? 1 : 0);
		if (extra > 0) extra--;
		return { user: p.user, owed: p.paid - share };
	});
	const out: Transfer[] = [];
	for (;;) {
		balance.sort((a, b) => a.owed - b.owed);
		const debtor = balance[0];
		const creditor = balance[balance.length - 1];
		const amount = Math.min(-debtor.owed, creditor.owed);
		if (amount <= 0) break;
		out.push({ from: debtor.user, to: creditor.user, amount });
		debtor.owed += amount;
		creditor.owed -= amount;
	}
	return out;
}
