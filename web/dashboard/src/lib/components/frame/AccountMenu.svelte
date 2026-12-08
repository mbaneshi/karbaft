<script lang="ts">
	import { DropdownMenu } from 'bits-ui';
	import Avatar from '../Avatar.svelte';
	import Icon from '../Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	let { username, accountHref, onsignout }: { username: string; accountHref: string; onsignout: () => void } = $props();
</script>

<DropdownMenu.Root dir="rtl">
	<DropdownMenu.Trigger class="account-trigger">
		<Avatar name={username} size={2} decorative />
		<span class="kit-visually-hidden">{KIT.account}:</span>
		<span class="name">{username}</span>
		<Icon name="chevron-down" size={16} />
	</DropdownMenu.Trigger>
	<DropdownMenu.Portal>
		<DropdownMenu.Content class="kit-popup" align="end" sideOffset={6}>
			<div class="kit-menu-label">{username}</div>
			<DropdownMenu.Item class="kit-menu-item">
				{#snippet child({ props })}
					<a {...props} href={accountHref}><span>{KIT.accountSettings}</span><Icon name="user" size={18} /></a>
				{/snippet}
			</DropdownMenu.Item>
			<DropdownMenu.Separator class="kit-menu-sep" />
			<DropdownMenu.Item class="kit-menu-item danger" onSelect={onsignout}>
				<span>{KIT.signOut}</span><Icon name="logout" size={18} />
			</DropdownMenu.Item>
		</DropdownMenu.Content>
	</DropdownMenu.Portal>
</DropdownMenu.Root>

<style>
	:global(.account-trigger) {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		min-block-size: var(--kit-size-touch);
		padding-inline: 0.25rem 0.5rem;
		border: 0;
		border-radius: var(--kit-radius-pill);
		background: none;
		color: var(--color-text-default);
		font: inherit;
		cursor: pointer;
	}
	:global(.account-trigger:hover) {
		background: var(--kit-color-surface-hover);
	}
	:global(.account-trigger:focus-visible) {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	@media (max-width: 47.99rem) {
		.name {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
	}
</style>
