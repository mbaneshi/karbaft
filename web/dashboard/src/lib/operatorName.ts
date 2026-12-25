/** The server's word when the operator typed no name (`DEFAULT_OPERATOR_NAME`). */
const UNNAMED = 'ارائه‌دهندهٔ سرویس';

/** The name the operator typed; empty for none, so each sentence uses its own language's words. */
export const typedOperator = (name: string | undefined): string => (!name || name === UNNAMED ? '' : name);
