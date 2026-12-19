<?php
/**
 * Plugin Name: Blogeditor-bro
 * Description: Lar drengen blogeditor bruke REST-API-et på vegne av personen som er logget inn der.
 * Version: 0.3.0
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
 * Blogeditor sier selv bare hvem personen er:
 *
 *   X-Blogeditor-Bruker  e-posten til personen som er logget inn i Blogeditor
 *
 * Stemmer 1 og 2, og finnes det en bruker i WordPress med den e-posten,
 * gjelder kallet som den brukeren. Alt annet avgjør WordPress selv, med
 * brukerens egne rettigheter. Broen gir ingen rettigheter.
 *
 * Adressen på forbindelsen leses ikke fra REMOTE_ADDR. WordPress-imaget
 * har mod_remoteip slått på, og da er REMOTE_ADDR det som står i
 * X-Forwarded-For: noe den som kaller, kan skrive selv. Broen leser
 * derfor BLOGEDITOR_AVSENDER, som Apache setter fra forbindelsen
 * (blogeditor-bro.conf). Den er riktig enten mod_remoteip er på eller av.
 * Mangler den, er broen av.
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
