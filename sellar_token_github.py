# -*- coding: utf-8 -*-
"""
RITUAL DE SELLADO — Token GitHub de r1ch0n
==========================================
Este script se ejecuta UNA SOLA VEZ para sellar el token en el vault.
Después de ejecutarlo: ELIMÍNALO o ya no contiene el token (está en memoria).

⚠️  ESTE ARCHIVO NO DEBE SUBIRSE A GIT.
"""

import sys
import os

# Añadir raíz del Orbe al path
sys.path.insert(0, os.path.dirname(__file__))
from batallon.vault_soldier import VaultOrbe

def ritual_de_sellado():
    print("\n🔐 RITUAL DE SELLADO — Orbe de Verix")
    print("=" * 45)

    # ── El token viene como argumento de línea de comandos ──────────────────
    # Así NUNCA queda registrado en el historial del shell si se borra luego.
    if len(sys.argv) < 2:
        print("\n[ERROR] Uso: python sellar_token_github.py <TOKEN>")
        print("  El token no debe escribirse en este archivo.")
        sys.exit(1)

    token_raw = sys.argv[1].strip()

    if not token_raw.startswith("ghp_") and not token_raw.startswith("github_pat_"):
        print("[AVISO] El token no tiene formato GitHub estándar. ¿Continuar? (s/n): ", end="")
        if input().strip().lower() != "s":
            print("[CANCELADO]")
            sys.exit(0)

    v = VaultOrbe()

    # ── Sellar el token principal ────────────────────────────────────────────
    ok = v.guardar(
        nombre="GITHUB_PAT_RICHON",
        valor=token_raw,
        categoria="CREDENCIAL_GIT"
    )

    # ── Sellar también el endpoint base ──────────────────────────────────────
    v.guardar(
        nombre="GITHUB_API_BASE",
        valor="https://api.github.com",
        categoria="CONFIG_GIT"
    )

    v.guardar(
        nombre="GITHUB_USER",
        valor="drxteren",
        categoria="CONFIG_GIT"
    )

    # ── Borrar el arg de memoria (Python no garantiza esto al 100% pero ayuda)
    sys.argv[1] = "***SELLADO***"
    token_raw = None

    if ok:
        print("\n✅ Token sellado con éxito en el vault orbital.")
        print("   El valor está cifrado con clave derivada de esta máquina.")
        print("   NADIE puede leerlo sin estar en esta PC.")
        print("\n[ENTRADAS EN VAULT]:")
        for e in v.listar_entradas():
            print(f"  • {e['nombre']} | {e['categoria']} | huella={e['checksum']}")
        print("\n⚠️  Ahora puedes eliminar este archivo (sellar_token_github.py)")
        print("   o dejarlo — ya NO contiene el token, solo lo recibe por argumento.")
    else:
        print("\n❌ Error al sellar. Revisa permisos y rutas del Santuario.")

if __name__ == "__main__":
    ritual_de_sellado()
