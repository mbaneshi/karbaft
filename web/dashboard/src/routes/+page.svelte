<script lang="ts">
	import OperatorHome from './control/OperatorHome.svelte';
	import { OPERATOR_HOME_FIRST, operator } from './control/gate';
	import { allowed } from '$lib/menu';
	import { session } from '$lib/session.svelte';
	import SiteOverview from './SiteOverview.svelte';
	import StaffHome from './StaffHome.svelte';

	// A role given only exact grants, none of them the site's state: the ready
	// secretary and writer. Known once the shell has asked who is signed in.
	const narrow = $derived(
		session.perms.length > 0 && !allowed(session.perms, 'site:status') && !session.perms.some((p) => p.endsWith(':*'))
	);

	/**
	 * The home address chooses (#804). On the control room, for a person who
	 * holds `fleet:read`, it draws the operator home; for everyone else, and
	 * on every other site, the site overview, which is the file this page was
	 * until now. Nothing is drawn or asked until the site has said who it is.
	 * With `OPERATOR_HOME_FIRST` off the gate is never asked and the site
	 * overview draws at once.
	 */
	let who = $state<boolean | null>(OPERATOR_HOME_FIRST ? null : false);

	$effect(() => {
		if (!OPERATOR_HOME_FIRST) return;
		let live = true;
		operator().then((yes) => live && (who = yes));
		return () => {
			live = false;
		};
	});
</script>

{#if narrow}
	<StaffHome perms={session.perms} />
{:else if who === true}
	<OperatorHome />
{:else if who === false}
	<SiteOverview />
{/if}
