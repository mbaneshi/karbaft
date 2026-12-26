import { bilingual } from '$lib/i18n';
import { DELIVERY_WHY as EN_DELIVERY_WHY } from './en/delivery';
import { DELIVERY_WHY as PT_DELIVERY_WHY } from './pt/delivery';

/** Why a text did not reach the phone, by the server's `provider:code`. A code without words here is shown without a reason. */
export const DELIVERY_WHY: Record<string, string> = bilingual({
	'kavenegar:6': 'مخابرات آن را نرساند',
	'kavenegar:11': 'شاید گوشی خاموش یا خارج از دسترس بوده',
	'kavenegar:13': 'ارسال لغو شد و هزینه‌اش برگشت',
	'kavenegar:14': 'گیرنده پیامک این نوع خط را بسته است',
	'smsgate:Failed': 'گوشی فرستنده نتوانست آن را بفرستد'
}, EN_DELIVERY_WHY, PT_DELIVERY_WHY);
