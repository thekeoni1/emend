#!/usr/bin/env bash
# gen-table.sh <width-table binary> <unpacked fonts dir>: prints the width
# table of specs/0057-autofit.md (ruling C: ten faces) to stdout.
set -euo pipefail
T=$1; U=$2
C=usr/share/fonts/truetype/crosextra; L=usr/share/fonts/truetype/liberation; D=usr/share/fonts/truetype/dejavu
exec "$T" table \
 --face CARLITO_REGULAR="$U/carlito/$C/Carlito-Regular.ttf" \
 --face CARLITO_BOLD="$U/carlito/$C/Carlito-Bold.ttf" \
 --face LIBERATION_SANS_REGULAR="$U/liberation/$L/LiberationSans-Regular.ttf" \
 --face LIBERATION_SANS_BOLD="$U/liberation/$L/LiberationSans-Bold.ttf" \
 --face LIBERATION_SERIF_REGULAR="$U/liberation/$L/LiberationSerif-Regular.ttf" \
 --face LIBERATION_SERIF_BOLD="$U/liberation/$L/LiberationSerif-Bold.ttf" \
 --face LIBERATION_MONO_REGULAR="$U/liberation/$L/LiberationMono-Regular.ttf" \
 --face LIBERATION_MONO_BOLD="$U/liberation/$L/LiberationMono-Bold.ttf" \
 --face DEJAVU_SANS_REGULAR="$U/dejavu/$D/DejaVuSans.ttf" \
 --face DEJAVU_SANS_BOLD="$U/dejavu/$D/DejaVuSans-Bold.ttf" \
 --same-as U+00AD=U+002D \
 --note 'Source: three Ubuntu packages, fetched by apt-get download and unpacked' \
 --note 'without an install; no font file is in this repository. By package file sha256:' \
 --note '  fonts-crosextra-carlito 20230309-2 (SIL Open Font License 1.1)' \
 --note '    c238087a909a4f1d1c5c1a5e1ed42ab9cb522f09ea2715e8deab6ee2751b9a01' \
 --note '  fonts-liberation 1:2.1.5-3build1 (SIL Open Font License 1.1)' \
 --note '    47f156bc945cfc69cf2f2a0c19b8c82b67a685738d3846673462de6a73266e1b' \
 --note '  fonts-dejavu-core 2.37-8build1 (Bitstream Vera licence; DejaVu changes public domain)' \
 --note '    f4606b12eb41ddf7932d3a1ebc2019f9bbf90d0824943a2dc0c77a00f43019f2' \
 --note 'Faces read, by file sha256:' \
 --note "  $C/Carlito-Regular.ttf" \
 --note '    f6418f708baede9789daef5d458c0f53d2a888af9820e8062934e504fedc6595' \
 --note "  $C/Carlito-Bold.ttf" \
 --note '    bb5d20f79b82599ec72983597437373a80f2d2085fa91fc144fd74e876a594db' \
 --note "  $L/LiberationSans-Regular.ttf" \
 --note '    075e71be4c58beda172ecb574a799308f04c3d054c6a5b7434954d3b0f1b28d8' \
 --note "  $L/LiberationSans-Bold.ttf" \
 --note '    b72c65e551d653b54217ffad0d1454ce0657e4e8d4a28bcc79e0acd2598f4bf3' \
 --note "  $L/LiberationSerif-Regular.ttf" \
 --note '    350f4ffd773cae53560c63dca3d89a5070595614fde12f772bf43feb63d81064' \
 --note "  $L/LiberationSerif-Bold.ttf" \
 --note '    bb033fae52dcbf67a55494a08829aaa788324624d72a195af7f93da3061c928f' \
 --note "  $L/LiberationMono-Regular.ttf" \
 --note '    d18235f1e874771f4eaec3ddd6ddb4db849d334bdc6930c5c2185d9344834e62' \
 --note "  $L/LiberationMono-Bold.ttf" \
 --note '    50464e64aaadea741fb9516748aee296d570439406be11d63df22294e77ba867' \
 --note "  $D/DejaVuSans.ttf" \
 --note '    b4c632e3cdf9acc7f28758fb5a323c8524d7fc6660d46904d9b6cbe2809c419c' \
 --note "  $D/DejaVuSans-Bold.ttf" \
 --note '    e1d733afbbfce842a1b43dced0c9885a76a4e67290dc7e690c4e9b76ebfc7d23' \
 --note 'The record of the step: records/logs/m10p4-p1.'
