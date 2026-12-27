//! European Portuguese for the public site's fixed wording (`t()`).
//! DRAFT: written by an agent, not yet read by a native pt-PT reader.
//!
//! A key without a line here shows in English, never in Persian; the test
//! below names every key that is missing.

pub const PT: &[(&str, &str)] = &[
    ("sample_site", crate::sample_site::LINE_PT),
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
    ("bk_closed_t", "A marcação não está disponível"),
    (
        "bk_closed_m",
        "Esta secção de marcações está fechada ou não existe.",
    ),
    ("bk_unknown_t", "Marcação não encontrada"),
    (
        "bk_unknown_m",
        "A ligação está errada ou a marcação já não existe.",
    ),
    ("bk_many_t", "Demasiadas tentativas"),
    (
        "bk_many_m",
        "Demasiadas tentativas; volte a tentar dentro de alguns minutos.",
    ),
    ("bk_smsmany_t", "Demasiadas mensagens"),
    (
        "bk_smsmany_m",
        "Foram enviadas demasiadas mensagens com códigos; volte a tentar daqui a pouco.",
    ),
    ("bk_cap_t", "Este número atingiu o limite de marcações"),
    (
        "bk_cap_m",
        "Este número já tem uma marcação futura; contacte-nos para fazer outra.",
    ),
    ("bk_smsfail_t", "Não foi possível enviar a mensagem"),
    (
        "bk_smsfail_m",
        "O envio do SMS falhou; volte a tentar dentro de alguns minutos.",
    ),
    (
        "bk_wrongmany_m",
        "Demasiados códigos errados; volte a tentar dentro de alguns minutos.",
    ),
    (
        "bk_wrongcode",
        "O código não está certo; pode tentar mais {n} vezes.",
    ),
    ("bk_link_t", "Esta ligação não é válida"),
    (
        "bk_link_m",
        "Esta ligação não é válida ou já foi utilizada.",
    ),
    ("bk_any_soonest", "Qualquer um (hora mais próxima)"),
    ("bk_any", "Qualquer um"),
    ("bk_who", "Com quem pretende a marcação?"),
    (
        "bk_sms",
        "O seu código de confirmação da marcação em {site}: {code}",
    ),
    ("bk_st_booked", "A sua marcação está feita"),
    ("bk_st_confirmed", "A sua marcação está confirmada"),
    (
        "bk_st_pending",
        "O seu pedido ficou registado; o estabelecimento responde-lhe",
    ),
    ("bk_st_attended", "Esta marcação já se realizou"),
    ("bk_st_cancelled", "Esta marcação foi cancelada"),
    ("bk_st_gone", "Esta marcação já não está válida"),
    (
        "bk_none",
        "De momento não há horários livres; contacte-nos.",
    ),
    (
        "bk_off",
        "A marcação online não está disponível de momento.",
    ),
    (
        "bk_off_call",
        "A marcação online não está disponível de momento; ligue-nos.",
    ),
    ("bk_pick_service", "Escolha um serviço:"),
    ("bk_service", "Serviço"),
    ("bk_with", "Com"),
    ("bk_day", "Dia"),
    ("bk_time", "Hora"),
    ("bk_change", "Alterar"),
    ("bk_pick_day", "Escolha um dia:"),
    ("bk_book", "Marcar"),
    ("bk_pick_time", "escolha uma hora."),
    ("bk_full_name", "Nome completo"),
    ("bk_mobile", "Telemóvel"),
    (
        "bk_day_full",
        "Este dia não tem horas livres; escolha outro dia.",
    ),
    ("bk_earlier", "Dias anteriores"),
    ("bk_later", "Dias seguintes"),
    ("bk_back", "Voltar"),
    ("bk_back_home", "Voltar à página inicial"),
    ("bk_tracking", "Código de acompanhamento"),
    (
        "bk_track_note",
        "Guarde o código de acompanhamento; indique-o quando nos contactar ou alterar a marcação.",
    ),
    ("bk_your_appt", "A sua marcação"),
    ("bk_ticket", "Comprovativo de marcação"),
    ("bk_ticket_link", "Comprovativo de marcação (para imprimir)"),
    ("bk_print", "Imprimir"),
    ("bk_provider", "Com"),
    ("bk_place", "Morada"),
    (
        "bk_ticket_note",
        "Traga este comprovativo e indique o código de acompanhamento.",
    ),
    ("bk_cancel_t", "Cancelar a marcação"),
    ("bk_cancelled_now", "A marcação foi cancelada"),
    (
        "bk_cancel_ask",
        "Se não puder comparecer, cancele para libertar a hora para outra pessoa.",
    ),
    (
        "bk_cancel_no",
        "Já não é possível cancelar esta marcação online; ligue-nos",
    ),
    ("bk_code_title", "Código de confirmação"),
    ("bk_code_h", "Introduza o código de confirmação"),
    (
        "bk_code_p",
        "Introduza o código de 6 dígitos que enviámos por SMS. Guardamos esta hora para si durante alguns minutos.",
    ),
    ("bk_code_label", "Código de confirmação"),
    ("bk_confirm", "Confirmar a marcação"),
    ("bk_expired_t", "O tempo acabou"),
    ("bk_expired_h", "A reserva desta hora terminou"),
    (
        "bk_expired_p",
        "Esta hora foi libertada. Se ainda a quiser, escolha de novo o dia e a hora.",
    ),
    ("bk_again", "Escolher de novo"),
    ("bk_taken_t", "Essa hora foi ocupada"),
    ("bk_taken_h", "Essa hora acabou de ser ocupada"),
    (
        "bk_taken_p",
        "Alguém a marcou primeiro, ou já não pode ser marcada. As suas escolhas foram mantidas; escolha outra hora.",
    ),
    ("bk_other_time", "Escolher outra hora"),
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
    (
        "appointments.none",
        "Os visitantes não veem esta secção: ainda não há nenhum serviço ativo.",
    ),
    ("appointments.minutes", "minutos"),
    ("shop.cart", "Carrinho"),
    ("shop.cart.empty", "O seu carrinho está vazio."),
    ("shop.cart.add", "Adicionar ao carrinho"),
    ("shop.cart.added", "Adicionado ao seu carrinho."),
    ("shop.cart.qty", "Quantidade"),
    ("shop.cart.more", "Mais um"),
    ("shop.cart.less", "Menos um"),
    ("shop.cart.remove", "Remover"),
    ("shop.cart.unit", "Cada"),
    (
        "shop.cart.gone",
        "Este produto já não está à venda e não conta para o total.",
    ),
    ("shop.cart.stock", "Esgotado; não conta para o total."),
    (
        "shop.cart.price",
        "O preço é sob consulta e não conta para o total. Envie um pedido a partir da página do produto.",
    ),
    ("shop.cart.items", "Total dos produtos"),
    ("shop.order.this", "Encomendar este produto"),
    ("shop.order.go", "Continuar para a encomenda"),
    ("shop.order.title", "Finalizar encomenda"),
    ("shop.order.summary", "A sua encomenda"),
    ("shop.order.edit", "Alterar o carrinho"),
    (
        "shop.order.changed",
        "A lista mudou. Verifique-a e faça a encomenda novamente.",
    ),
    (
        "shop.order.left_out",
        "A encomenda não foi feita: este produto não pode ser comprado agora:",
    ),
    (
        "shop.order.rest",
        "O resto do carrinho e o que escreveu continuam aqui. Para encomendar sem este produto, faça a encomenda novamente.",
    ),
    (
        "shop.order.price_changed",
        "Um preço ou o custo da entrega mudou e a encomenda não foi feita. Se aceitar o novo total, faça a encomenda novamente. Novo total:",
    ),
    (
        "shop.order.closed",
        "Esta loja não está a aceitar encomendas online neste momento.",
    ),
    ("shop.order.buyer", "Quem recebe"),
    ("shop.order.name", "Nome completo"),
    ("shop.order.mobile", "Telemóvel"),
    ("shop.order.province", "Distrito"),
    ("shop.order.city", "Localidade"),
    ("shop.order.address", "Morada"),
    ("shop.order.postal", "Código postal (opcional)"),
    (
        "shop.order.postal_bad",
        "Um código postal tem dez algarismos.",
    ),
    (
        "shop.order.postal_bad_pt",
        "O código postal tem este formato: 1000-001.",
    ),
    ("shop.order.note", "Observações (opcional)"),
    ("shop.order.delivery", "Entrega"),
    ("shop.order.free", "Grátis"),
    (
        "shop.order.before_delivery",
        "A entrega não está incluída neste valor; aparece quando escolher o modo de entrega.",
    ),
    ("shop.order.pick_delivery", "Escolha um modo de entrega."),
    ("shop.order.pick_payment", "Escolha um modo de pagamento."),
    ("shop.order.total", "Total"),
    ("shop.order.payment", "Pagamento"),
    ("shop.order.on_delivery", "Pagamento na entrega"),
    ("shop.order.card", "Transferência para cartão"),
    (
        "shop.order.agree",
        "Aceito que estes dados sejam guardados para entregar a minha encomenda.",
    ),
    ("shop.order.privacy", "Privacidade"),
    ("shop.order.place", "Fazer encomenda"),
    ("shop.order.placed", "A sua encomenda foi feita."),
    (
        "shop.order.already",
        "Este formulário já foi enviado. Para uma nova encomenda, comece outra vez pelo carrinho.",
    ),
    (
        "shop.order.card_later",
        "Nada é pago agora; o número do cartão aparece na página da encomenda depois de esta ser confirmada.",
    ),
    (
        "shop.order.delivery_pay",
        "Recebe os produtos e paga na altura.",
    ),
    (
        "shop.order.not_payment",
        "Fazer a encomenda não é um pagamento.",
    ),
    ("shop.order.sum_with", "Total com"),
    (
        "shop.order.optional",
        "Código postal e observações (opcional)",
    ),
    ("shop.order.province_pick", "Escolha um distrito"),
    (
        "shop.order.next_card",
        "Transfira o valor para o cartão abaixo e escreva mais abaixo os últimos quatro algarismos do seu cartão.",
    ),
    (
        "shop.order.next_delivery",
        "Não tem de fazer mais nada; a loja prepara a encomenda e paga na entrega.",
    ),
    (
        "shop.order.stock_first",
        "Primeiro confirmamos que os produtos estão disponíveis.",
    ),
    (
        "shop.order.card_wait",
        "Primeiro confirmamos que os produtos estão disponíveis. Não transfira dinheiro até lá; o número do cartão aparece nesta página depois da confirmação.",
    ),
    (
        "shop.order.money_back",
        "A encomenda foi cancelada; o seu dinheiro será devolvido.",
    ),
    (
        "shop.order.money_returned",
        "O seu dinheiro foi devolvido. Data:",
    ),
    (
        "shop.order.lost",
        "Se perder esta ligação, ligue para a loja e indique o número da encomenda.",
    ),
    (
        "shop.order.here_card",
        "O número do cartão e o estado da encomenda aparecem nesta ligação; guarde-a.",
    ),
    (
        "shop.order.here",
        "O estado da encomenda aparece nesta ligação; guarde-a.",
    ),
    (
        "shop.order.cancelled_ask",
        "Esta encomenda foi cancelada. Se tiver alguma dúvida, fale com a loja.",
    ),
    ("shop.order.contact", "Falar com a loja"),
    ("shop.order.copy", "Copiar a ligação"),
    ("shop.order.copied", "Copiado"),
    ("shop.order.tracking", "Código de seguimento da encomenda"),
    ("shop.order.number", "Encomenda"),
    ("shop.order.state", "Estado"),
    ("shop.order.state.new", "Recebida"),
    ("shop.order.state.confirmed", "Confirmada"),
    ("shop.order.state.packed", "Embalada"),
    ("shop.order.state.sent", "Enviada"),
    ("shop.order.state.delivered", "Entregue"),
    ("shop.order.state.cancelled", "Cancelada"),
    ("shop.order.pay_state", "Pagamento"),
    ("shop.order.pay.unpaid", "Por pagar"),
    ("shop.order.pay.claimed", "Em verificação"),
    ("shop.order.pay.paid", "Pago"),
    ("shop.order.pay.refunded", "Reembolsado"),
    ("shop.order.to", "Telemóvel de quem recebe"),
    ("shop.pay.how", "Pagamento por transferência"),
    ("shop.pay.send", "Transfira este valor para este cartão:"),
    ("shop.pay.holder", "Em nome de"),
    (
        "shop.pay.digits",
        "Os últimos quatro algarismos do seu cartão ou o número da transferência",
    ),
    ("shop.pay.said", "Já paguei"),
    (
        "shop.pay.thanks",
        "Recebemos a sua nota; o estado muda aqui depois de verificada.",
    ),
    (
        "shop.pay.bad",
        "Escreva apenas os últimos quatro algarismos do seu cartão, ou o número da transferência (no máximo 12 algarismos), e não o número completo do cartão.",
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
    use std::collections::BTreeSet;

    /// Every key of the three-language tables: this crate's and the modules',
    /// read from the source so that a key added later is seen.
    fn keys() -> BTreeSet<&'static str> {
        let mut keys = BTreeSet::new();
        for line in include_str!("wording.rs").lines() {
            let line = line.trim_start();
            if let Some((key, _)) = line.strip_prefix('"').and_then(|l| l.split_once("\" => (")) {
                keys.insert(key);
            }
        }
        for (source, prefix) in [
            (include_str!("../../modules/shop/src/pages.rs"), "shop."),
            (
                include_str!("../../modules/shop/src/order_pages.rs"),
                "shop.",
            ),
            (
                include_str!("../../modules/appointments/src/block.rs"),
                "appointments.",
            ),
        ] {
            let (_, table) = source.split_once("const WORDING").expect("a table");
            let (table, _) = table.split_once("\n];").expect("its end");
            keys.extend(table.split('"').filter(|p| {
                p.strip_prefix(prefix).is_some_and(|rest| {
                    !rest.is_empty()
                        && rest
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c == '.' || c == '_')
                })
            }));
        }
        keys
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
        let missing: Vec<_> = keys.iter().filter(|k| get(k).is_none()).collect();
        assert!(missing.is_empty(), "no Portuguese line for {missing:?}");
        for key in keys {
            assert_eq!(marks(t(Lang::Pt, key)), marks(t(Lang::En, key)), "{key}");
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
        for text in PT.iter().map(|(_, t)| *t).chain([pack]) {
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
    }
}
