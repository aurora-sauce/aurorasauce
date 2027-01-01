"""Aurora Sauce Language のパッケージ。"""

from importlib.metadata import PackageNotFoundError, version

try:
    __version__ = version("aurora-sauce-language")
except PackageNotFoundError:  # 💡 インストールせずソースから使う場合
    __version__ = "2.71.1"

__all__ = ["__version__"]
