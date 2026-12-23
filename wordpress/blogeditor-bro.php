<?php
/**
 * Plugin Name: Blogeditor-bro
 * Description: Lar drengen blogeditor bruke REST-API-et på vegne av personen som er logget inn der.
 * Version: 0.5.0
 *
 * Fasit: KODE15AS/blogeditor, wordpress/blogeditor-bro.php. Legges i
 * wp-content/mu-plugins/ hos WordPress. Trenger Apache-oppsettet i
 * wordpress/blogeditor-bro.conf, som legges i /etc/apache2/conf-enabled/.
 *
 * Det er ingen hemmelighet mellom Blogeditor og WordPress (norm
 * «kontoer», Jørn 19.12.2026). WordPress kjenner igjen Blogeditor slik
 * kontrakten i rutr-gateway sier («Identitet i rutr og X-Rutr-Drengr»):
 *
 *   1. Forbindelsen kommer fra rutr-gateway: adressen på forbindelsen
 *      står i BLOGEDITOR_KILDER.
 *   2. rutr-gateway har satt X-Rutr-Drengr: blogeditor. Rutr fjerner
 *      overskriften fra den som kaller, og setter sin egen etter hvilket
 *      nett kallet kom fra.
 *
 * Blogeditor sier selv bare hvem personen er, slik Kontakter oppgir det:
 *
 *   X-Blogeditor-Bruker  e-posten til personen som er logget inn i Blogeditor
 *   X-Blogeditor-Navn    navnet i Kontakter, i base64 (UTF-8)
 *   X-Blogeditor-Person  den faste id-en, «kontakter:<sub>»
 *
 * Stemmer 1 og 2, gjelder kallet som brukeren i WordPress med den
 * e-posten. Hver person er sin egen bruker, og vises med navnet sitt i
 * Kontakter (Jørn 21.12.2026). Finnes ikke brukeren, lager broen den,
 * som redaktør. Endres navnet i Kontakter, endres visningsnavnet her ved
 * neste kall. Alt annet avgjør WordPress selv, med brukerens egne
 * rettigheter. Hvem som får skrive og publisere i Blogeditor, avgjør
 * Kontakter (rettigheten blogeditor:redigere).
 *
 * Den faste id-en skrives på innlegget når det lagres
 * (_blogeditor_person), fordi navn og e-post kan endres.
 *
 * Adressen på forbindelsen leses ikke fra REMOTE_ADDR. WordPress-imaget
 * har mod_remoteip slått på, og da er REMOTE_ADDR det som står i
 * X-Forwarded-For: noe den som kaller, kan skrive selv. Broen leser
 * derfor BLOGEDITOR_AVSENDER, som Apache setter fra forbindelsen
 * (blogeditor-bro.conf). Den er riktig enten mod_remoteip er på eller av.
 * Mangler den, er broen av.
 *
 * Stilen på tittelen (justering og størrelse) settes i Blogeditor, og
 * lagres på innlegget i blogeditor_tittel_justering og
 * blogeditor_tittel_storrelse. Tittelen er ikke en blokk, så broen
 * legger stilen på tittelen på siden for innlegget: .entry-title i
 * temaet Sydney, .wp-block-post-title i blokktemaer. Størrelsen gjelder
 * stor skjerm; på nettbrett og mobil blir den to tredjedeler, som i
 * Sydney (48 og 32).
 *
 * 0.5.0 mot 0.4.0: stilen på tittelen.
 *
 * 0.4.0 mot 0.3.0: personen lages som bruker når hen mangler, navnet
 * følger Kontakter, og id-en skrives på innlegget.
 *
 * 0.3.0 mot 0.2.0: BLOGEDITOR_AVSENDER i stedet for REMOTE_ADDR, og
 * oppsettet heter BLOGEDITOR_KILDER, ikke BLOGEDITOR_RUTR. Et kall som
 * sier X-Blogeditor-Bruker uten å komme fra Blogeditor, får 403 med
 * grunnen i stedet for å gjelde som et kall uten innlogging.
 *
 * Oppsett, i wp-config.php eller i miljøet:
 *
 *   BLOGEDITOR_KILDER  adressen til rutr-gateway på nettet til WordPress
 *                      (i drift 172.31.200.82). Flere skilles med komma.
 *                      Uten den er broen av.
 */

if (!defined('ABSPATH')) {
    exit;
}

/** Navnet rutr-gateway gir Blogeditor (drengregisteret). */
const BLOGEDITOR_BRO_DRENGR = 'blogeditor';

function blogeditor_bro_oppsett($navn) {
    if (defined($navn)) {
        return constant($navn);
    }
    $verdi = getenv($navn);
    return $verdi === false ? '' : $verdi;
}

/** Grunnen til at et kall fra Blogeditor ble avvist. Tom: ikke avvist. */
$GLOBALS['blogeditor_bro_avvist'] = '';
/** Kallet kom fra Blogeditor, og gjelder som personen. */
$GLOBALS['blogeditor_bro_godtatt'] = false;

/** Navnet i Kontakter, slik Blogeditor oppga det. Tomt når det mangler. */
function blogeditor_bro_navn() {
    $navn = base64_decode((string) ($_SERVER['HTTP_X_BLOGEDITOR_NAVN'] ?? ''), true);
    return $navn === false ? '' : mb_substr(sanitize_text_field($navn), 0, 120);
}

/** Den faste id-en til personen. Tom når den mangler eller ikke er gyldig. */
function blogeditor_bro_person() {
    $id = (string) ($_SERVER['HTTP_X_BLOGEDITOR_PERSON'] ?? '');
    return preg_match('/^[a-z]+:[A-Za-z0-9@._+-]{1,120}$/', $id) ? $id : '';
}

/**
 * Lager brukeren for en person som skriver i Blogeditor for første gang.
 * Flaten gjør flere kall samtidig når den starter. Låsen i databasen gjør
 * at bare ett av dem lager brukeren, og de andre finner den.
 */
function blogeditor_bro_ny_bruker($epost, $navn) {
    global $wpdb;
    if ((int) $wpdb->get_var("SELECT GET_LOCK('blogeditor_bro_ny_bruker', 10)") !== 1) {
        return new WP_Error('blogeditor_bro', 'Fikk ikke låsen for å lage brukeren. Prøv igjen.');
    }
    try {
        clean_user_cache(0);
        $id = (int) $wpdb->get_var($wpdb->prepare("SELECT ID FROM $wpdb->users WHERE user_email = %s LIMIT 1", $epost));
        if ($id) {
            return $id;
        }
        $grunn = sanitize_user(strstr($epost, '@', true), true) ?: 'blogeditor';
        $login = $grunn;
        for ($n = 2; username_exists($login); $n++) {
            $login = $grunn . $n;
        }
        return wp_insert_user(array(
            'user_login' => $login,
            'user_email' => $epost,
            'user_pass' => wp_generate_password(40, true, true),
            'display_name' => $navn !== '' ? $navn : $login,
            'role' => 'editor',
        ));
    } finally {
        $wpdb->query("SELECT RELEASE_LOCK('blogeditor_bro_ny_bruker')");
    }
}

add_filter('determine_current_user', function ($bruker) {
    // Et kall som ikke sier at det er på vegne av noen, er et vanlig kall.
    if (!isset($_SERVER['HTTP_X_BLOGEDITOR_BRUKER'])) {
        return $bruker;
    }
    $avvis = function ($grunn) {
        $GLOBALS['blogeditor_bro_avvist'] = $grunn;
        return false;
    };
    $kilder = array_filter(array_map('trim', explode(',', (string) blogeditor_bro_oppsett('BLOGEDITOR_KILDER'))));
    if (!$kilder) {
        return $avvis('Broen til Blogeditor er ikke satt opp i WordPress: BLOGEDITOR_KILDER mangler.');
    }
    // Satt av Apache fra forbindelsen. En overskrift med samme navn fra
    // den som kaller, havner i HTTP_BLOGEDITOR_AVSENDER og leses ikke.
    $avsender = (string) ($_SERVER['BLOGEDITOR_AVSENDER'] ?? '');
    if ($avsender === '') {
        return $avvis('Broen til Blogeditor er ikke satt opp i WordPress: blogeditor-bro.conf mangler i Apache.');
    }
    if (!in_array($avsender, $kilder, true)) {
        return $avvis('Kallet kom ikke fra rutr-gateway.');
    }
    if ((string) ($_SERVER['HTTP_X_RUTR_DRENGR'] ?? '') !== BLOGEDITOR_BRO_DRENGR) {
        return $avvis('rutr-gateway sier ikke at kallet kommer fra Blogeditor.');
    }
    $epost = sanitize_email((string) $_SERVER['HTTP_X_BLOGEDITOR_BRUKER']);
    if ($epost === '') {
        return $avvis('Blogeditor sa ikke hvem som er logget inn.');
    }
    $navn = blogeditor_bro_navn();
    $funnet = get_user_by('email', $epost);
    if (!$funnet) {
        $id = blogeditor_bro_ny_bruker($epost, $navn);
        if (is_wp_error($id)) {
            return $avvis("Fikk ikke laget en bruker i WordPress for $epost: " . $id->get_error_message());
        }
        $funnet = get_user_by('id', $id);
    } elseif ($navn !== '' && $funnet->display_name !== $navn) {
        wp_update_user(array('ID' => $funnet->ID, 'display_name' => $navn));
    }
    $GLOBALS['blogeditor_bro_godtatt'] = true;
    return $funnet->ID;
}, 20);

add_filter('rest_authentication_errors', function ($feil) {
    if ($GLOBALS['blogeditor_bro_avvist'] !== '') {
        return new WP_Error('blogeditor_bro', $GLOBALS['blogeditor_bro_avvist'], array('status' => 403));
    }
    return $feil;
}, 5);

// Den faste id-en til den som sist lagret innlegget fra Blogeditor.
add_action('rest_after_insert_post', function ($innlegg) {
    $person = blogeditor_bro_person();
    if ($GLOBALS['blogeditor_bro_godtatt'] && $person !== '') {
        update_post_meta($innlegg->ID, '_blogeditor_person', $person);
    }
});

// Stilen på tittelen, satt i Blogeditor.
add_action('init', function () {
    $kan = function ($tillatt, $nokkel, $innlegg) {
        return current_user_can('edit_post', $innlegg);
    };
    register_post_meta('post', 'blogeditor_tittel_justering', array(
        'type' => 'string',
        'single' => true,
        'default' => '',
        'show_in_rest' => array('schema' => array('type' => 'string', 'enum' => array('', 'center', 'right'))),
        'auth_callback' => $kan,
    ));
    register_post_meta('post', 'blogeditor_tittel_storrelse', array(
        'type' => 'integer',
        'single' => true,
        'default' => 0,
        'show_in_rest' => array('schema' => array('type' => 'integer', 'minimum' => 0, 'maximum' => 120)),
        'auth_callback' => $kan,
    ));
});

add_action('wp_head', function () {
    if (!is_singular('post')) {
        return;
    }
    $id = get_queried_object_id();
    $justering = get_post_meta($id, 'blogeditor_tittel_justering', true);
    $storrelse = (int) get_post_meta($id, 'blogeditor_tittel_storrelse', true);
    $tittel = '.single .entry-header .entry-title, .single .wp-block-post-title';
    $css = '';
    if (in_array($justering, array('center', 'right'), true)) {
        $css .= "$tittel { text-align: $justering; }\n";
    }
    if ($storrelse > 0 && $storrelse <= 120) {
        $liten = (int) round($storrelse * 32 / 48);
        $css .= "@media (min-width: 992px) { $tittel { font-size: {$storrelse}px; } }\n";
        $css .= "@media (max-width: 991px) { $tittel { font-size: {$liten}px; } }\n";
    }
    if ($css !== '') {
        echo "<style id=\"blogeditor-tittel\">\n$css</style>\n";
    }
}, 100);
