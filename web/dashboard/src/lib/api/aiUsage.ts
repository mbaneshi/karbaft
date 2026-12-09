import { request } from './core';

/** One model call's telemetry row. There is no message content in it, by design. */
export interface AiInvocation {
	id: number | string;
	at: string;
	turn_ref: string | null;
	call_index: number;
	conversation_id: string | null;
	actor_sub: string | null;
	agent_sub: string | null;
	provider: string | null;
	model: string | null;
	prompt_tokens: number | null;
	completion_tokens: number | null;
	cached_tokens: number | null;
	reasoning_tokens: number | null;
	estimated_cost_rial: number | null;
	list_price_rial: number | null;
	customer_charge_rial: number | null;
	currency: string | null;
	latency_ms: number | null;
	status: string;
	error_category: string | null;
	tool_call_names: string[];
}

export const aiInvocations = (limit = 100) =>
	request<{ items: AiInvocation[] }>('GET', `/v1/ai/invocations?limit=${limit}`);
