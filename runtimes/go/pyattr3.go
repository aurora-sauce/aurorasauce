// 📌 組み込み型のメソッド一覧（hasattr・getattrの正確さのため）
package main

var pyStrMethods = map[string]bool{
	"capitalize": true, "casefold": true, "center": true,
	"count": true, "encode": true, "endswith": true,
	"expandtabs": true, "find": true, "format": true,
	"format_map": true, "index": true, "join": true,
	"ljust": true, "lower": true, "lstrip": true,
	"partition": true, "removeprefix": true, "removesuffix": true,
	"replace": true, "rfind": true, "rindex": true, "rjust": true,
	"rpartition": true, "rsplit": true, "rstrip": true,
	"split": true, "splitlines": true, "startswith": true,
	"strip": true, "swapcase": true, "title": true, "upper": true,
	"zfill": true, "isalnum": true, "isalpha": true,
	"isascii": true, "isdecimal": true, "isdigit": true,
	"isidentifier": true, "islower": true, "isnumeric": true,
	"isprintable": true, "isspace": true, "istitle": true,
	"isupper": true,
}
var pyListMethods = map[string]bool{
	"append": true, "clear": true, "copy": true, "count": true,
	"extend": true, "index": true, "insert": true, "pop": true,
	"remove": true, "reverse": true, "sort": true,
}
var pyTupleMethods = map[string]bool{"count": true, "index": true}
var pyDictMethods = map[string]bool{
	"clear": true, "copy": true, "fromkeys": true, "get": true,
	"items": true, "keys": true, "pop": true, "popitem": true,
	"setdefault": true, "update": true, "values": true,
}
var pySetMethods = map[string]bool{
	"add": true, "clear": true, "copy": true, "difference": true,
	"difference_update": true, "discard": true,
	"intersection": true, "intersection_update": true,
	"isdisjoint": true, "issubset": true, "issuperset": true,
	"pop": true, "remove": true, "symmetric_difference": true,
	"symmetric_difference_update": true, "union": true,
	"update": true,
}
var pyBytesMethods = map[string]bool{
	"capitalize": true, "center": true, "count": true,
	"decode": true, "endswith": true, "find": true,
	"fromhex": true, "hex": true, "index": true, "join": true,
	"ljust": true, "lower": true, "lstrip": true,
	"partition": true, "removeprefix": true, "removesuffix": true,
	"replace": true, "rfind": true, "rindex": true, "rjust": true,
	"rpartition": true, "rsplit": true, "rstrip": true,
	"split": true, "splitlines": true, "startswith": true,
	"strip": true, "title": true, "upper": true, "zfill": true,
	"isalnum": true, "isalpha": true, "isascii": true,
	"isdigit": true, "islower": true, "isspace": true,
	"istitle": true, "isupper": true,
}
var pyByteArrayMethods = map[string]bool{
	"append": true, "clear": true, "copy": true, "extend": true,
	"insert": true, "pop": true, "remove": true, "reverse": true,
}
