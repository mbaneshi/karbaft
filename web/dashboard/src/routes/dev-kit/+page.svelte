<script lang="ts">
	import { me } from '$lib/api/auth';
	import { allowed } from '$lib/menu';
	import {
		Avatar,
		Badge,
		Button,
		Checkbox,
		Combobox,
		DatePicker,
		DateRangePicker,
		Dialog,
		EmptyState,
		ErrorPanel,
		Link,
		NumberField,
		PageHeader,
		Select,
		Sheet,
		Skeleton,
		Tabs,
		TextField,
		Toggle,
		Tooltip,
		toasts
	} from '$lib/components';
	import type { Range } from '$lib/components/types';

	let permitted = $state<boolean | null>(null);
	$effect(() => {
		me().then(
			(u) => (permitted = allowed(u.perms, 'kit:view')),
			() => (permitted = false)
		);
	});

	let name = $state('');
	let amount = $state<number | null>(12);
	let city = $state('');
	let province = $state('');
	let agree = $state(true);
	let live = $state(false);
	let day = $state<string | null>('2026-12-08');
	let range = $state<Range>({ start: '2026-12-01', end: '2026-12-08' });
	let tab = $state('overview');
	let dialogOpen = $state(false);
	let sheetOpen = $state(false);

	const cities = [
		{ value: 'thr', label: 'تهران' },
		{ value: 'isf', label: 'اصفهان' },
		{ value: 'shz', label: 'شیراز' },
		{ value: 'tbz', label: 'تبریز' },
		{ value: 'msh', label: 'مشهد' }
	];
	const provinces = [
		'آذربایجان شرقی', 'آذربایجان غربی', 'اردبیل', 'اصفهان', 'البرز', 'ایلام', 'بوشهر', 'تهران',
		'چهارمحال و بختیاری', 'خراسان جنوبی', 'خراسان رضوی', 'خراسان شمالی', 'خوزستان', 'زنجان',
		'سمنان', 'سیستان و بلوچستان', 'فارس', 'قزوین', 'قم', 'کردستان', 'کرمان', 'کرمانشاه',
		'کهگیلویه و بویراحمد', 'گلستان', 'گیلان', 'لرستان', 'مازندران', 'مرکزی', 'هرمزگان', 'همدان', 'یزد'
	].map((p, i) => ({ value: String(i + 1), label: p }));
</script>

{#if permitted === false}
	<ErrorPanel title="دسترسی ندارید" message="این صفحه فقط برای مدیر سایت است." />
{:else if permitted}
	<PageHeader title="کیت داشبورد" description="همهٔ اجزای پایه در یک صفحه، برای بازبینی و آزمون.">
		{#snippet actions()}
			<Button variant="secondary" icon="plus">ثانویه</Button>
			<Button variant="primary">ذخیره</Button>
		{/snippet}
	</PageHeader>

	<section class="kit-demo" aria-labelledby="g-buttons">
		<h2 id="g-buttons">دکمه و پیوند</h2>
		<div class="row">
			<Button variant="primary">اصلی</Button>
			<Button variant="secondary">ثانویه</Button>
			<Button variant="quiet">ساده</Button>
			<Button variant="danger">حذف</Button>
			<Button variant="primary" loading>در حال ذخیره</Button>
			<Button disabled>غیرفعال</Button>
		</div>
		<p>یک <Link href="#g-fields">پیوند درون متن</Link> برای نمونه.</p>
	</section>

	<section class="kit-demo" aria-labelledby="g-fields">
		<h2 id="g-fields">فیلدها</h2>
		<div class="grid">
			<TextField id="k-name" label="نام کسب‌وکار" bind:value={name} hint="همان نامی که مشتری می‌بیند." required />
			<TextField id="k-bad" label="ایمیل" value="نادرست" error="نشانی ایمیل درست نیست." />
			<NumberField id="k-amount" label="تعداد" bind:value={amount} min={1} max={99} hint="۱ تا ۹۹" />
			<Select id="k-city" label="شهر" options={cities} bind:value={city} />
			<Combobox id="k-prov" label="استان" options={provinces} bind:value={province} />
			<DatePicker id="k-day" label="تاریخ" bind:value={day} />
			<DateRangePicker id="k-range" label="بازهٔ گزارش" bind:value={range} />
		</div>
		<Checkbox id="k-agree" label="خبرنامه را بفرست" bind:checked={agree} hint="هفته‌ای یک بار." />
		<Toggle id="k-live" label="نمایش زنده" bind:checked={live} />
	</section>

	<section class="kit-demo" aria-labelledby="g-tabs">
		<h2 id="g-tabs">زبانه‌ها</h2>
		<Tabs
			label="بخش‌های گزارش"
			bind:value={tab}
			items={[
				{ value: 'overview', label: 'نمای کلی' },
				{ value: 'pages', label: 'صفحه‌ها' },
				{ value: 'sources', label: 'منبع‌ها' }
			]}
		>
			{#snippet panel(v)}<p>محتوای زبانهٔ «{v}».</p>{/snippet}
		</Tabs>
	</section>

	<section class="kit-demo" aria-labelledby="g-overlays">
		<h2 id="g-overlays">پنجره‌ها و اعلان‌ها</h2>
		<div class="row">
			<Button onclick={() => (dialogOpen = true)}>باز کردن گفتگو</Button>
			<Button onclick={() => (sheetOpen = true)}>باز کردن برگه</Button>
			<Button onclick={() => toasts.show('ذخیره شد.', 'success')}>اعلان موفق</Button>
			<Button onclick={() => toasts.show('ارسال نشد.', 'danger')}>اعلان خطا</Button>
			<Tooltip text="این راهنمای کوتاه است.">
				{#snippet children(props)}<Button {...props} variant="quiet" icon="info">راهنما</Button>{/snippet}
			</Tooltip>
		</div>
		<Dialog bind:open={dialogOpen} title="حذف این مورد؟" description="این کار برگشت‌پذیر نیست.">
			<p>مورد «نمونه» برای همیشه حذف می‌شود.</p>
			{#snippet actions()}
				<Button onclick={() => (dialogOpen = false)}>انصراف</Button>
				<Button variant="danger" onclick={() => (dialogOpen = false)}>حذف</Button>
			{/snippet}
		</Dialog>
		<Sheet bind:open={sheetOpen} title="پالایه‌ها">
			<Select id="k-sheet-city" label="شهر" options={cities} bind:value={city} />
			{#snippet actions()}<Button variant="primary" onclick={() => (sheetOpen = false)}>اعمال</Button>{/snippet}
		</Sheet>
	</section>

	<section class="kit-demo" aria-labelledby="g-status">
		<h2 id="g-status">وضعیت</h2>
		<div class="row">
			<Badge>پیش‌نویس</Badge>
			<Badge tone="info">در صف</Badge>
			<Badge tone="success">منتشر شد</Badge>
			<Badge tone="warning">در انتظار</Badge>
			<Badge tone="danger">ناموفق</Badge>
			<Avatar name="سارا احمدی" />
			<Avatar name="admin" />
		</div>
		<Skeleton lines={3} />
		<EmptyState title="هنوز پیامی نیست" text="وقتی فرمی پر شود، اینجا می‌آید.">
			{#snippet action()}<Button variant="primary" icon="plus">ساختن فرم</Button>{/snippet}
		</EmptyState>
		<ErrorPanel message="ارتباط با سرور برقرار نشد." onretry={() => void toasts.show('دوباره امتحان شد.')} />
	</section>
{/if}

<style>
	.kit-demo {
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		padding: var(--space-inset-card);
		margin-block-end: var(--space-gap-stack);
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--kit-font-size-lg);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		column-gap: var(--space-gap-stack);
	}
</style>
