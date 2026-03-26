import os
import subprocess
import datetime

# --- CONFIGURACIÓN DEL SOLDADO ---
NOMBRE_SOLDADO = "GITHUB_SENTINEL"
REPOS_PATH = r"C:\Users\Usuario\Desktop\Taller_Orbe_Verix\orbe"
LOG_SANTUARIO = r"C:\Users\Usuario\Desktop\Orbe_Santuario\4_Registros_Del_Orbe\orbe_log.txt"

def informar_mision(mensaje):
    timestamp = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    log_entry = f"[{timestamp}] [SOLDADO: {NOMBRE_SOLDADO}] {mensaje}\n"
    with open(LOG_SANTUARIO, "a", encoding="utf-8") as f:
        f.write(log_entry)
    print(log_entry.strip())

def verificar_estado_git():
    informar_mision("Escaneando integridad del repositorio GitHub...")
    try:
        # Usamos git status para ver el estado local
        res = subprocess.run(["git", "status"], cwd=REPOS_PATH, capture_output=True, text=True)
        if res.returncode == 0:
            informar_mision("Repo en orden. Listo para sincronizar.")
            return True
        else:
            informar_mision(f"Alerta: Git reportó problemas: {res.stderr}")
            return False
    except Exception as e:
        informar_mision(f"Error crítico de patrulla: {str(e)}")
        return False

if __name__ == "__main__":
    informar_mision("Soldado GitHub Sentinel activo. Vigilando el código de r1ch0n.")
    verificar_estado_git()
