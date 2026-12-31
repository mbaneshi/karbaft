//! European Portuguese for the public site's fixed wording (`t()`).
//! DRAFT: written by an agent, not yet read by a native pt-PT reader.
//!
//! A key without a line here shows in English, never in Persian; the test
//! below names every key that is missing.

pub const PT: &[(&str, &str)] = &[
    ("sample_site", crate::LINE_PT),
    (
        "sample_discarded",
        "Este é um site de exemplo; o seu pedido não foi registado em lado nenhum.",
    ),
    (
        "sample_closed",
        "Este é um site de exemplo; os formulários estão fechados e nada é registado.",
    ),
    ("sample_contact", "Contactar {brand}"),
    ("not_open", "Esta secção ainda não está aberta."),
    (
        "only_samples",
        "Por enquanto há aqui apenas exemplos; esta secção ainda não está aberta.",
    ),
    (
        "err_questions",
        "As perguntas deste formulário mudaram; reveja-as, por favor.",
    ),
    (
        "err_busy",
        "O site está ocupado neste momento. O que escreveu continua aqui; envie novamente dentro de instantes.",
    ),
    ("err_choice", "Escolha uma das opções da lista."),
    (
        "demo_down",
        "Esta demonstração não está disponível de momento; envie um pedido e entraremos em contacto consigo.",
    ),
    ("demo_request", "Enviar pedido"),
    (
        "owner_code",
        "O seu código de acesso ao painel de {site}: {code}\nNão dê este código a ninguém.",
    ),
    (
        "phone_changed",
        "O telefone de acesso ao painel de {site} foi alterado.\nSe não reconhece esta alteração, avise o responsável do site.",
    ),
    ("setup_mail_subject", "O seu site {site} está pronto"),
    (
        "setup_mail_text",
        "O seu site {site} está pronto. Abra esta ligação para definir a palavra-passe (uma vez, no prazo de 72 horas):\n{link}",
    ),
    (
        "piece_unread",
        "Não foi possível ler um bloco guardado aqui; o seu conteúdo não está na página.",
    ),
    ("main_nav", "Principal"),
    ("footer_nav", "Rodapé"),
    ("menu_toggle", "Menu"),
    ("bar_label", "Ações rápidas"),
    ("bar_call", "Ligar"),
    ("bar_book", "Marcar"),
    ("blog", "Blogue"),
    ("privacy", "Privacidade"),
    ("admin_login", "Acesso de administrador"),
    ("member_login", "Iniciar sessão"),
    ("dark_mode", "Modo escuro"),
    ("credit", "Desenhado e desenvolvido por:"),
    ("not_found_title", "Página não encontrada"),
    ("not_found_text", "Voltar à página inicial"),
    ("blog_title", "Blogue"),
    ("no_posts", "Ainda não há artigos publicados."),
    ("all_posts", "Todos os artigos"),
    ("member_sign_in", "Iniciar sessão"),
    ("member_account", "A sua conta"),
    (
        "member_intro",
        "Introduza o seu número de telemóvel; enviamos um código de {digits} dígitos por SMS. Se não tiver conta, é criada uma.",
    ),
    ("member_phone", "Número de telemóvel"),
    ("member_send_code", "Enviar código"),
    (
        "member_privacy",
        "Ao iniciar sessão, aceita {link}a forma como guardamos os seus dados{end}.",
    ),
    ("member_code_h", "Introduza o código"),
    (
        "member_code_sent",
        "O código foi enviado para o número terminado em {hint} e é válido durante {minutes} minutos.",
    ),
    ("member_code", "Código de acesso"),
    ("member_change", "Alterar o número ou pedir um código novo"),
    ("member_since", "Membro desde"),
    ("member_sessions", "Sessões ativas"),
    ("member_export", "Descarregar os meus dados"),
    ("member_sign_out", "Terminar sessão"),
    ("member_erase", "Apagar a minha conta"),
    (
        "member_erase_text",
        "A sua conta e todas as suas sessões serão apagadas e não podem ser recuperadas. Pode permanecer em cópias de segurança até 30 dias.",
    ),
    (
        "member_erase_confirm",
        "Quero que a minha conta seja apagada.",
    ),
    ("member_erased_h", "Conta apagada"),
    (
        "member_erased_text",
        "A sua conta e as respetivas sessões foram apagadas. Pode voltar a iniciar sessão quando quiser.",
    ),
    (
        "member_unavailable",
        "O início de sessão ainda não está disponível neste site.",
    ),
    ("member_home", "Voltar à página inicial"),
    (
        "member_err_phone",
        "Esse número de telemóvel não é válido. Introduza um número como +351 912 345 678.",
    ),
    (
        "member_err_too_many",
        "Demasiados pedidos. Volte a tentar daqui a pouco.",
    ),
    (
        "member_err_sms",
        "De momento não foi possível enviar o SMS. Volte a tentar dentro de alguns minutos.",
    ),
    (
        "member_err_wrong",
        "O código não está certo. Tentativas restantes: {n}.",
    ),
    (
        "member_err_no_code",
        "Este código já não é válido. Peça um código novo.",
    ),
    (
        "member_err_burnt",
        "O código foi introduzido incorretamente demasiadas vezes e foi anulado. Peça um código novo.",
    ),
    (
        "member_err_confirm",
        "Para apagar a conta, assinale a caixa de confirmação.",
    ),
    (
        "member_wait",
        "O último código ainda é válido. Pode pedir um novo daqui a {n} s.",
    ),
    (
        "member_sms",
        "O seu código de acesso para {site}: {code}\nNão dê este código a ninguém.",
    ),
    ("form_name", "Nome"),
    ("form_phone", "Telefone"),
    ("form_message", "Mensagem"),
    ("form_send", "Enviar"),
    (
        "form_thanks",
        "Obrigado, recebemos a sua mensagem e entraremos em contacto em breve.",
    ),
    (
        "form_thanks_compact",
        "Obrigado, recebemos o seu pedido e entraremos em contacto em breve.",
    ),
    ("form_consent", "Aceito ser contactado sobre este pedido."),
    ("err_required", "Este campo é obrigatório."),
    ("err_min", "Este campo não pode ficar vazio."),
    ("err_max", "O texto é mais longo do que o permitido."),
    (
        "err_phone",
        "Introduza um número de telefone válido, com o indicativo do país, como +351 912 345 678.",
    ),
    ("err_value", "Este valor não é válido."),
    (
        "err_consent",
        "Assinale esta caixa para enviar o seu pedido.",
    ),
    ("contact_phone", "Telefone"),
    ("contact_mobile", "Telemóvel"),
    ("contact_email", "Email"),
    ("contact_bale", "Mensagem no Bale"),
    ("contact_map", "Ver no mapa"),
    ("ba_before", "Antes"),
    ("ba_after", "Depois"),
    ("gallery", "Galeria"),
    ("alert_note", "Nota"),
    ("alert_tip", "Dica"),
    ("alert_important", "Importante"),
    ("alert_warning", "Aviso"),
    ("alert_caution", "Cuidado"),
    ("shop.products", "Produtos"),
    (
        "shop.busy",
        "O site está ocupado neste momento. O que escreveu continua aqui; envie novamente dentro de instantes.",
    ),
    (
        "shop.limit",
        "Demasiadas tentativas. O que escreveu continua aqui; envie novamente dentro de alguns minutos.",
    ),
    ("nav_products", "Produtos"),
    ("shop.path", "Caminho de navegação"),
    ("shop.categories", "Categorias"),
    ("shop.all", "Todos"),
    ("shop.none", "Ainda não há produtos aqui."),
    (
        "shop.none_preview",
        "Ainda não há nada publicado, por isso os visitantes não veem esta secção.",
    ),
    (
        "shop.none_in_category",
        "Ainda não há nada publicado nesta categoria, por isso os visitantes não veem esta secção.",
    ),
    ("shop.empty", "A nossa lista ainda não está disponível."),
    ("shop.call", "Contacte-nos"),
    ("shop.in", "Em stock"),
    ("shop.no_photo", "Sem fotografia"),
    ("shop.call_title", "Preço sob consulta"),
    (
        "shop.call_note",
        "Serviços e produtos com orçamento quando nos contactar.",
    ),
    ("shop.find", "Procurar um produto"),
    ("shop.search", "Pesquisar"),
    ("shop.search_hint", "Nome ou código do produto"),
    ("shop.sort", "Ordenar por"),
    ("shop.sort.newest", "Mais recentes"),
    ("shop.sort.cheapest", "Mais baratos"),
    ("shop.sort.dearest", "Mais caros"),
    ("shop.min", "Preço a partir de (toman)"),
    ("shop.max", "Preço até (toman)"),
    ("shop.only_in", "Só em stock"),
    ("shop.filters", "Preço e stock"),
    ("shop.apply", "Mostrar"),
    ("shop.clear", "Limpar filtros"),
    ("shop.count", "produtos"),
    (
        "shop.no_match",
        "Nenhum produto corresponde a estes filtros.",
    ),
    ("shop.photos", "Fotografias do produto"),
    ("shop.photo", "Fotografia"),
    ("shop.specs", "Características"),
    ("shop.about", "Descrição"),
    ("shop.related", "Produtos relacionados"),
    ("shop.out", "Esgotado"),
    ("shop.more", "Mais produtos"),
    ("shop.code", "Código do produto"),
    ("shop.has", "Sim"),
    ("shop.hasnt", "Não"),
    ("shop.request", "Pedir para comprar"),
    (
        "shop.thanks",
        "Obrigado, recebemos o seu pedido e entraremos em contacto em breve.",
    ),
    ("shop.name", "Nome"),
    ("shop.phone", "Telefone"),
    ("shop.message", "Mensagem"),
    ("shop.send", "Enviar pedido"),
    ("bk_back_home", "Voltar à página inicial"),
    (
        "bk_off",
        "A marcação online não está disponível de momento.",
    ),
    ("bk_closed_t", "A marcação não está disponível"),
    (
        "bk_closed_m",
        "Esta secção de marcações está fechada ou não existe.",
    ),
];

pub fn get(key: &str) -> Option<&'static str> {
    PT.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wording::t;
    use karb_core::text::Lang;
    use std::collections::{BTreeMap, BTreeSet};

    /// Every key of the public wording: this crate's and the modules', read
    /// from the source so that a key added later is seen. `true` where the
    /// module's own table already has the key in Portuguese.
    fn keys() -> BTreeMap<&'static str, bool> {
        let mut keys = BTreeMap::new();
        for line in include_str!("wording.rs").lines() {
            let line = line.trim_start();
            if let Some((key, _)) = line.strip_prefix('"').and_then(|l| l.split_once("\" => (")) {
                keys.insert(key, false);
            }
        }
        for (source, table_start, prefix) in [
            (
                include_str!("../../modules/shop/src/pages.rs"),
                "const WORDING",
                "shop.",
            ),
            (
                include_str!("../../modules/appointments/src/block.rs"),
                "const WORDING",
                "appointments.",
            ),
            (
                include_str!("../../modules/appointments/src/booking_words.rs"),
                "const BOOKING_WORDS",
                "bk_",
            ),
        ] {
            let (_, table) = source.split_once(table_start).expect("a table");
            let (table, _) = table.split_once("\n];").expect("its end");
            for (code, key, _) in rows(table) {
                if key.starts_with(prefix) {
                    *keys.entry(key).or_insert(false) |= code == "pt";
                }
            }
        }
        keys
    }

    /// The entries of a module's word table as its source spells them:
    /// language, key, and the text where it is written as a string. A table
    /// is one block for each language: `("pt", &[("key", "text"), ..])`.
    fn rows(source: &'static str) -> Vec<(&'static str, &'static str, Option<&'static str>)> {
        let parts: Vec<&str> = source.split('"').collect();
        let mut out = Vec::new();
        let mut code = "";
        // Strings are the odd parts; the one before each ends in `(` where
        // the string opens a block or an entry.
        for i in (1..parts.len().saturating_sub(1)).step_by(2) {
            if !parts[i - 1].trim_end().ends_with('(') {
                continue;
            }
            let after = parts[i + 1].trim();
            if ["fa", "ar", "en", "pt"].contains(&parts[i]) && after.contains("&[") {
                code = parts[i];
            } else if !code.is_empty() && after.starts_with(',') {
                out.push((code, parts[i], (after == ",").then(|| parts[i + 2])));
            }
        }
        out
    }

    /// The Portuguese texts the modules carry in their own tables.
    fn module_portuguese() -> Vec<&'static str> {
        let mut out = Vec::new();
        for source in [
            include_str!("../../modules/appointments/src/block.rs"),
            include_str!("../../modules/appointments/src/booking_words.rs"),
        ] {
            for (code, _, text) in rows(source) {
                if code == "pt" {
                    out.extend(text);
                }
            }
        }
        out
    }

    fn marks(s: &str) -> BTreeSet<&str> {
        s.split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}'))
            .map(|(name, _)| name)
            .collect()
    }

    #[test]
    fn every_key_has_its_portuguese_line() {
        let keys = keys();
        assert!(keys.len() >= 170, "{}", keys.len());
        // Here, or in the module's own table.
        let missing: Vec<_> = keys
            .iter()
            .filter(|(k, in_module)| !**in_module && get(k).is_none())
            .map(|(k, _)| k)
            .collect();
        assert!(missing.is_empty(), "no Portuguese line for {missing:?}");
        for key in keys.keys() {
            assert_eq!(
                marks(t(Lang::Pt, key, |_, _| None)),
                marks(t(Lang::En, key, |_, _| None)),
                "{key}"
            );
        }
    }

    /// European Portuguese: the Brazilian word for a thing is refused. A
    /// visitor is never addressed as "tu" or "você" either.
    #[test]
    fn no_portuguese_line_uses_a_brazilian_word() {
        const REFUSED: &str = "celular endereço cep frete retirada cadastro \
            cadastrar salvar equipe contato contatar faturamento cotação registro usuário \
            tela você tu";
        let pack = include_str!("../../../showcases/showcase-portuguese/pack.json");
        for text in PT
            .iter()
            .map(|(_, t)| *t)
            .chain(module_portuguese())
            .chain([pack])
        {
            let lower = text.to_lowercase();
            for word in lower.split(|c: char| !c.is_alphabetic()) {
                assert!(
                    !REFUSED.split_whitespace().any(|r| r == word),
                    "{word}: {text}"
                );
            }
        }
    }

    #[test]
    fn a_portuguese_line_is_never_persian_and_no_key_is_twice() {
        let mut seen = BTreeSet::new();
        for (key, text) in PT {
            assert!(seen.insert(*key), "{key}");
            assert!(
                !text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)),
                "{key}"
            );
        }
        let module = module_portuguese();
        assert!(module.len() >= 69, "{}", module.len());
        for text in module {
            assert!(
                !text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)),
                "{text}"
            );
        }
    }
}
