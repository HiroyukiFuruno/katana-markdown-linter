"""ラッパーが起動したサーバーも含めて検証を終了する。"""
import os
import signal
import subprocess


def stop_server(process: subprocess.Popen[str]) -> str:
    def terminate(force: bool) -> None:
        if os.name == "posix":
            # 親が先に終了しても、専用プロセスグループの子がパイプを保持し得る。
            try:
                os.killpg(process.pid, signal.SIGKILL if force else signal.SIGTERM)
            except ProcessLookupError:
                pass
        elif force:
            process.kill()
        else:
            process.terminate()

    terminate(False)
    try:
        _, stderr = process.communicate(timeout=5)
    except subprocess.TimeoutExpired:
        terminate(True)
        _, stderr = process.communicate(timeout=5)
    return stderr or ""
