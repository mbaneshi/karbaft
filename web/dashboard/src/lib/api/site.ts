import { keepUntilWrite, request } from './core';

/** `GET /v1/site/info` (S2): who the site is and who runs it for its owner. */
export interface SiteInfo {
	site_name: string;
	/** The language the site is written in (`fa`, `ar`, `en`, `pt`). */
	language?: string;
	/** `[operator] name` from the site config; a neutral default when unset. */
	operator_name: string;
	/** True when the site config has its own Bale bot (`[bale]`); without one the code flow can't run. */
	bale_bot: boolean;
	/** True when this site is the control room (`[control_room]`): the fleet page is shown only then. */
	control_room?: boolean;
	/** True when the assistant can answer here: a provider is configured and the `ai` setting lets a call through. */
	assistant?: boolean;
	/** True when this person may attach a document to a question (the engine's switch is on). */
	documents?: boolean;
	/** With `documents`: the largest file read now. */
	document_max_bytes?: number;
	/** The site's currency code (`IRR`, `EUR`): what every amount on its screens counts in. */
	currency?: string;
	/** The site's IANA time zone (`Asia/Tehran`): which day it is there. */
	timezone?: string;
	/** The site's country (ISO 3166-1, `IR`), from its config. */
	country?: string;
}
export const siteInfo = () => keepUntilWrite('site/info', () => request<SiteInfo>('GET', '/v1/site/info'));

/** `GET /v1/version` (S4): the running release and the commit it was built from. */
export interface VersionInfo {
	version: string;
	build: string;
}
export const version = () => request<VersionInfo>('GET', '/v1/version');
