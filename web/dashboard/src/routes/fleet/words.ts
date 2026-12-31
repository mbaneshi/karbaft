import { bilingual } from '$lib/i18n';

/** The fleet screen's words that have a twin in every language. Persian first. */
export const WORDS = bilingual(
	{ moduleOff: 'بخش «ناوگان» خاموش است و گزارش سرورها ثبت نمی‌شود. آن را از صفحهٔ بخش‌ها روشن کنید.' },
	{ moduleOff: 'The Fleet module is off, so no server report is kept. Turn it on in Modules.' },
	{ moduleOff: 'O módulo Frota está desligado, por isso nenhum relatório de servidor é guardado. Ligue-o em Módulos.' }
);
