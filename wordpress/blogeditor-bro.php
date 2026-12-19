<?php
/**
 * Plugin Name: Blogeditor-bro
 * Description: Lar drengen blogeditor bruke REST-API-et på vegne av personen som er logget inn der.
 * Version: 0.2.0
 *
 * Fasit: KODE15AS/blogeditor, wordpress/blogeditor-bro.php. Legges i
 * wp-content/mu-plugins/ hos WordPress.
 *
 * Ingen delt hemmelighet (Jørn 19.12.2026). WordPress kjenner igjen
 * Blogeditor på identiteten fra rutr, etter kontrakten «Identitet i rutr»
 * i KODE15AS/rutr-gateway (README.md):
 *
 *   TCP-avsenderen (REMOTE_ADDR) er rutr-gateway på WordPress-drengens
 *   eget nett, og X-Rutr-Drengr er nøyaktig "blogeditor".
 *
 * Da bestemmer X-Blogeditor-Bruker (e-posten til personen som er logget
 * inn i Blogeditor) hvilken WordPress-bruker kallet gjelder som, med
 * brukerens egne rettigheter. Broen gir ingen rettigheter. Alle andre kall
 * gjelder som anonyme for broen. X-Forwarded-For brukes aldri, og
 * mod_remoteip må ikke skrive om REMOTE_ADDR hos WordPress.
 *
 * Oppsett, i wp-config.php eller i miljøet:
 *
 *   BLOGEDITOR_RUTR  adressen til rutr-gateway på drengens eget nett
 *                    (.2 i nettet fra drengregisteret). Uten den er broen av.
 */

if (!defined('ABSPATH')) {
    exit;
}

function blogeditor_bro_oppsett($navn) {
    if (defined($navn)) {
        return constant($navn);
    }
    $verdi = getenv($navn);
    return $verdi === false ? '' : $verdi;
}

function blogeditor_bro_fra_blogeditor() {
    $rutr = trim((string) blogeditor_bro_oppsett('BLOGEDITOR_RUTR'));
    return $rutr !== ''
        && ($_SERVER['REMOTE_ADDR'] ?? '') === $rutr
        && ($_SERVER['HTTP_X_RUTR_DRENGR'] ?? '') === 'blogeditor';
}

/** Grunnen til at et kall fra Blogeditor ble avvist. Tom: ikke avvist. */
$GLOBALS['blogeditor_bro_avvist'] = '';

add_filter('determine_current_user', function ($bruker) {
    if (!blogeditor_bro_fra_blogeditor()) {
        return $bruker;
    }
    $epost = sanitize_email((string) ($_SERVER['HTTP_X_BLOGEDITOR_BRUKER'] ?? ''));
    $funnet = $epost === '' ? false : get_user_by('email', $epost);
    if (!$funnet) {
        $GLOBALS['blogeditor_bro_avvist'] = $epost === ''
            ? 'Blogeditor sa ikke hvem som er logget inn.'
            : "Ingen bruker i WordPress har e-posten $epost.";
        return false;
    }
    return $funnet->ID;
}, 20);

add_filter('rest_authentication_errors', function ($feil) {
    if ($GLOBALS['blogeditor_bro_avvist'] !== '') {
        return new WP_Error('blogeditor_bro', $GLOBALS['blogeditor_bro_avvist'], array('status' => 403));
    }
    return $feil;
}, 5);
