/** What the two reads of the sales numbers answer (`crates/modules/crm/src/sales_numbers.rs`). */
export type Stage = { stage: string; count: number };
export type DealNumbers = {
	numbers: {
		since: string;
		qualified: number;
		conversations: number;
		demos_prepared: number;
		proposals: number;
		negotiations: number;
		paying: number;
		unverified: number;
		collected_rial: number;
		goal: number;
		lost: number;
		open: number;
		with_demo: number;
		won: number;
		won_value_rial: number;
	};
	stages: Stage[];
	legacy: Stage[];
	lost_reasons: { reason: string; count: number }[];
	conversion: { from: string; to: string; entered: number; moved: number }[];
	sources: { source: string; deals: number; paying: number }[];
	weeks: { week: string; won: number }[];
};
export type Counts = { calls: number; messages: number; replies: number; demos: number };
export type ActivityNumbers = {
	activity: { demos_presented: number; contacts: number; replies: number; reply_rate: number | null };
	days: (Counts & { day: string })[];
	weeks: (Counts & { week: string })[];
};
