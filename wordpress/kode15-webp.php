<?php
/**
 * Plugin Name: KODE15 WebP
 * Description: Størrelsene WordPress lager av et JPEG- eller PNG-bilde, lagres som WebP. Originalen beholdes som den er. Erstatter Imagify (Jørn 23.12.2026).
 * Version: 1.0.0
 *
 * Fasit: KODE15AS/blogeditor, wordpress/kode15-webp.php. Kopieres til
 * wordpress-kode15-no/mu-plugins/. Kvaliteten er standarden i WordPress
 * for WebP (86).
 */

if (!defined('ABSPATH')) {
    exit;
}

add_filter('image_editor_output_format', function ($formater) {
    $formater['image/jpeg'] = 'image/webp';
    $formater['image/png'] = 'image/webp';
    return $formater;
});
