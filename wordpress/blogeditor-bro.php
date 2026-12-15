<?php
/**
 * Plugin Name: Blogeditor-bro
 * Description: Lar drengen blogeditor bruke REST-API-et på vegne av personen som er logget inn der.
 * Version: 0.1.0
 *
 * Fasit: KODE15AS/blogeditor, wordpress/blogeditor-bro.php. Legges i
 * wp-content/mu-plugins/ hos WordPress.
 *
 * Blogeditor sender to overskrifter på hvert kall:
 *
 *   X-Blogeditor-Token   hemmeligheten Blogeditor og WordPress deler
 *   X-Blogeditor-Bruker  e-posten til personen som er logget inn i Blogeditor
 *
 * Stemmer hemmeligheten, og finnes det en bruker i WordPress med den
 * e-posten, gjelder kallet som den brukeren. Alt annet avgjør WordPress
 * selv, med brukerens egne rettigheter. Broen gir ingen rettigheter.
 *
 * Oppsett, i wp-config.php eller i miljøet:
 *
 *   BLOGEDITOR_TOKEN_FIL  fila med hemmeligheten. Uten den er broen av.
 *   BLOGEDITOR_KILDER     valgfritt: adressene kallet får komme fra, med
 *                         komma mellom (adressen til rutr-gateway).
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

/** Grunnen til at et kall med overskriftene ble avvist. Tom: ikke avvist. */
$GLOBALS['blogeditor_bro_avvist'] = '';

add_filter('determine_current_user', function ($bruker) {
    if (!isset($_SERVER['HTTP_X_BLOGEDITOR_TOKEN'])) {
        return $bruker;
    }
    $avvis = function ($grunn) {
        $GLOBALS['blogeditor_bro_avvist'] = $grunn;
        return false;
    };
    $fil = blogeditor_bro_oppsett('BLOGEDITOR_TOKEN_FIL');
    $fasit = ($fil !== '' && is_readable($fil)) ? trim((string) file_get_contents($fil)) : '';
    if (strlen($fasit) < 32) {
        return $avvis('Broen til Blogeditor er ikke satt opp i WordPress.');
    }
    $kilder = array_filter(array_map('trim', explode(',', (string) blogeditor_bro_oppsett('BLOGEDITOR_KILDER'))));
    if ($kilder && !in_array($_SERVER['REMOTE_ADDR'] ?? '', $kilder, true)) {
        return $avvis('Kallet kom ikke fra rutr-gateway.');
    }
    if (!hash_equals($fasit, (string) $_SERVER['HTTP_X_BLOGEDITOR_TOKEN'])) {
        return $avvis('Hemmeligheten fra Blogeditor stemmer ikke.');
    }
    $epost = sanitize_email((string) ($_SERVER['HTTP_X_BLOGEDITOR_BRUKER'] ?? ''));
    $funnet = $epost === '' ? false : get_user_by('email', $epost);
    if (!$funnet) {
        return $avvis($epost === '' ? 'Blogeditor sa ikke hvem som er logget inn.' : "Ingen bruker i WordPress har e-posten $epost.");
    }
    return $funnet->ID;
}, 20);

add_filter('rest_authentication_errors', function ($feil) {
    if ($GLOBALS['blogeditor_bro_avvist'] !== '') {
        return new WP_Error('blogeditor_bro', $GLOBALS['blogeditor_bro_avvist'], array('status' => 403));
    }
    return $feil;
}, 5);
