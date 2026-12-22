// A site's pieces (UI primitives stage 5c-2, ADR 0039): the library, saving
// a piece or a new version, where a piece is used, and adopt (one changeset
// that pins every linked use to another version, previewed page by page).
import { request } from './core';
import { runCommand } from './commands';
import type { ChangesetView } from '$lib/types';
import type { Piece, PieceRow, Shipped } from '$lib/widgets/pieces';

/** Every stored piece version (a site has few). */
export const listPieces = () =>
	request<{ items: PieceRow[] }>('GET', '/v1/entities/composition?limit=200').then((r) => r.items);

/** Saves `piece` as the next version of its type; `baseVersion` is the latest seen, 0 for a new type. */
export const savePiece = (piece: Piece, baseVersion: number) =>
	runCommand<{ type: string; version: number }>('composition.save', { piece, base_version: baseVersion });

/** The base catalogue's twins (stage 5d): version 2 of some blocks, built from layout primitives. */
export const listShipped = () => request<Shipped[]>('GET', '/v1/compositions/shipped');

/** One linked use of a piece. */
export interface PieceUse {
	page_id: string;
	slug: string;
	title: string;
	instance: string;
	version: number;
}

export const pieceUses = (type: string) =>
	request<{ items: PieceUse[] }>('GET', `/v1/compositions/${encodeURIComponent(type)}/uses`).then((r) => r.items);

/** Proposes the changeset that moves every linked use of `type` to `to`; returns it. */
export const adoptPiece = (type: string, to: number) =>
	request<ChangesetView>('POST', `/v1/compositions/${encodeURIComponent(type)}/adopt`, { to });
