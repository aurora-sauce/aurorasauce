// 📌 生成コード: src/asl/__init__.py から gen.py で変換（手編集しない）
package main

var asl_init_PackageNotFoundError any = pyUnbound
var asl_init___all__ any = pyUnbound
var asl_init___version__ any = pyUnbound
var asl_init_version any = pyUnbound

func aslInit_init() {
	__name__ := "asl"
	_ = __name__
	asl_init_PackageNotFoundError = pyAttr(pyModuleOf("importlib.metadata"), "PackageNotFoundError")
	asl_init_version = pyAttr(pyModuleOf("importlib.metadata"), "version")
	func() {
		defer func() {
			t2_exc := recover()
			if t2_exc == nil {
				return
			}
			if pyExcMatches(t2_exc, pyLoadGlobal(asl_init_PackageNotFoundError, "PackageNotFoundError")) {
				pyCurrentExc = append(pyCurrentExc, t2_exc)
				defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
				asl_init___version__ = "2.70.1"
				return
			}
			panic(t2_exc)
		}()
		asl_init___version__ = pyCall(pyLoadGlobal(asl_init_version, "version"), []any{"aurora-sauce-language"}, nil)
	}()
	asl_init___all__ = &pyList{items: []any{"__version__"}}
}
