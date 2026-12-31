// 📌 date / datetime / timedelta（Pythonのdatetime相当）
package main

import (
	"fmt"
	"math/big"
	"strings"
	"time"
)

// 💡 日時は年月日時分秒マイクロ秒で保持する（tzなしが基本）
type pyDateTime struct {
	year, month, day     int
	hour, minute, second int
	microsecond          int
	dateOnly             bool
	timeOnly             bool
	tzOffsetMinutes      *int // 💡 Noneはtzなし
}

type pyDelta struct {
	micros *big.Int
}

func pyIsLeap(year int) bool {
	return year%4 == 0 && (year%100 != 0 || year%400 == 0)
}
func pyDaysInMonth(year, month int) int {
	switch month {
	case 2:
		if pyIsLeap(year) {
			return 29
		}
		return 28
	case 4, 6, 9, 11:
		return 30
	}
	return 31
}

// 💡 西暦1年1月1日からの日数（0始まり）
func pyDaysFromCivil(y, m, d int) int64 {
	// 💡 Howard Hinnantの算法（紀元前も扱える形）
	yy := int64(y)
	if m <= 2 {
		yy--
	}
	era := yy / 400
	if yy < 0 && yy%400 != 0 {
		era--
	}
	yoe := yy - era*400
	mp := int64(m)
	if mp > 2 {
		mp -= 3
	} else {
		mp += 9
	}
	doy := (153*mp+2)/5 + int64(d) - 1
	doe := yoe*365 + yoe/4 - yoe/100 + doy
	// 💡 1970-01-01基準の719468を、0001-01-01基準へ直す
	return era*146097 + doe - 719468 + 719162
}
func pyCivilFromDays(z int64) (y, m, d int) {
	z += 719468 - 719162
	era := z / 146097
	if z < 0 && z%146097 != 0 {
		era--
	}
	doe := z - era*146097
	yoe := (doe - doe/1460 + doe/36524 - doe/146096) / 365
	yy := yoe + era*400
	doy := doe - (365*yoe + yoe/4 - yoe/100)
	mp := (5*doy + 2) / 153
	dd := doy - (153*mp+2)/5 + 1
	mm := mp + 3
	if mp >= 10 {
		mm = mp - 9
	}
	if mm <= 2 {
		yy++
	}
	return int(yy), int(mm), int(dd)
}

func pyMakeDate(year, month, day int) *pyDateTime {
	if year < 1 || year > 9999 {
		panic(pyExc("ValueError", fmt.Sprintf(
			"year %d is out of range", year)))
	}
	if month < 1 || month > 12 {
		panic(pyExc("ValueError", "month must be in 1..12"))
	}
	if day < 1 || day > pyDaysInMonth(year, month) {
		panic(pyExc("ValueError", "day is out of range for month"))
	}
	return &pyDateTime{year: year, month: month, day: day, dateOnly: true}
}
func pyMakeDateTime(year, month, day, hour, minute, second, micro int) *pyDateTime {
	d := pyMakeDate(year, month, day)
	if hour < 0 || hour > 23 {
		panic(pyExc("ValueError", "hour must be in 0..23"))
	}
	if minute < 0 || minute > 59 {
		panic(pyExc("ValueError", "minute must be in 0..59"))
	}
	if second < 0 || second > 59 {
		panic(pyExc("ValueError", "second must be in 0..59"))
	}
	if micro < 0 || micro > 999999 {
		panic(pyExc("ValueError", "microsecond must be in 0..999999"))
	}
	d.dateOnly = false
	d.hour, d.minute, d.second, d.microsecond = hour, minute, second, micro
	return d
}

func (d *pyDateTime) ordinal() int64 {
	return pyDaysFromCivil(d.year, d.month, d.day) + 1
}
func (d *pyDateTime) weekday() int {
	// 💡 0001-01-01は月曜
	return int(pyDaysFromCivil(d.year, d.month, d.day) % 7)
}
func (d *pyDateTime) totalMicros() *big.Int {
	days := pyDaysFromCivil(d.year, d.month, d.day)
	secs := days*86400 + int64(d.hour)*3600 + int64(d.minute)*60 +
		int64(d.second)
	micros := new(big.Int).Mul(pyInt(secs), pyInt(1000000))
	return micros.Add(micros, pyInt(int64(d.microsecond)))
}
func pyDateTimeFromMicros(micros *big.Int, dateOnly bool) *pyDateTime {
	// 💡 床除算で日と時刻に分ける
	dayMicros := pyInt(86400 * 1000000)
	q, r := pyFloorDivMod(micros, dayMicros)
	if !q.IsInt64() {
		panic(pyExc("OverflowError", "date value out of range"))
	}
	y, m, dd := pyCivilFromDays(q.Int64())
	if y < 1 || y > 9999 {
		panic(pyExc("OverflowError", "date value out of range"))
	}
	rem := r.Int64()
	hour := rem / 3600000000
	rem %= 3600000000
	minute := rem / 60000000
	rem %= 60000000
	second := rem / 1000000
	micro := rem % 1000000
	return &pyDateTime{year: y, month: m, day: dd,
		hour: int(hour), minute: int(minute), second: int(second),
		microsecond: int(micro), dateOnly: dateOnly}
}

func (d *pyDateTime) String() string {
	if d.timeOnly {
		s := fmt.Sprintf("%02d:%02d:%02d", d.hour, d.minute, d.second)
		if d.microsecond != 0 {
			s += fmt.Sprintf(".%06d", d.microsecond)
		}
		return s + d.tzSuffix()
	}
	s := fmt.Sprintf("%04d-%02d-%02d", d.year, d.month, d.day)
	if d.dateOnly {
		return s
	}
	s += fmt.Sprintf(" %02d:%02d:%02d", d.hour, d.minute, d.second)
	if d.microsecond != 0 {
		s += fmt.Sprintf(".%06d", d.microsecond)
	}
	return s + d.tzSuffix()
}
func (d *pyDateTime) tzSuffix() string {
	if d.tzOffsetMinutes == nil {
		return ""
	}
	off := *d.tzOffsetMinutes
	sign := "+"
	if off < 0 {
		sign = "-"
		off = -off
	}
	return fmt.Sprintf("%s%02d:%02d", sign, off/60, off%60)
}
func (d *pyDateTime) isoformat() string {
	if d.dateOnly || d.timeOnly {
		return d.String()
	}
	s := fmt.Sprintf("%04d-%02d-%02dT%02d:%02d:%02d",
		d.year, d.month, d.day, d.hour, d.minute, d.second)
	if d.microsecond != 0 {
		s += fmt.Sprintf(".%06d", d.microsecond)
	}
	return s + d.tzSuffix()
}
func (d *pyDateTime) repr() string {
	if d.timeOnly {
		if d.microsecond != 0 {
			return fmt.Sprintf("datetime.time(%d, %d, %d, %d)",
				d.hour, d.minute, d.second, d.microsecond)
		}
		return fmt.Sprintf("datetime.time(%d, %d, %d)",
			d.hour, d.minute, d.second)
	}
	if d.dateOnly {
		return fmt.Sprintf("datetime.date(%d, %d, %d)",
			d.year, d.month, d.day)
	}
	if d.microsecond != 0 {
		return fmt.Sprintf("datetime.datetime(%d, %d, %d, %d, %d, %d, %d)",
			d.year, d.month, d.day, d.hour, d.minute, d.second,
			d.microsecond)
	}
	return fmt.Sprintf("datetime.datetime(%d, %d, %d, %d, %d, %d)",
		d.year, d.month, d.day, d.hour, d.minute, d.second)
}
func (d *pyDateTime) equal(o *pyDateTime) bool {
	if d.dateOnly != o.dateOnly || d.timeOnly != o.timeOnly {
		// 💡 dateとdatetimeは等しくない
		if d.timeOnly || o.timeOnly {
			return false
		}
		return false
	}
	return d.totalMicros().Cmp(o.totalMicros()) == 0 &&
		pyTzEqual(d, o)
}
func pyTzEqual(a, b *pyDateTime) bool {
	if a.tzOffsetMinutes == nil || b.tzOffsetMinutes == nil {
		return a.tzOffsetMinutes == nil && b.tzOffsetMinutes == nil
	}
	return *a.tzOffsetMinutes == *b.tzOffsetMinutes
}
func (d *pyDateTime) compare(o *pyDateTime) int {
	if d.timeOnly != o.timeOnly ||
		(d.dateOnly != o.dateOnly && !d.timeOnly) {
		panic(pyExc("TypeError",
			"can't compare datetime.datetime to datetime.date"))
	}
	// 💡 tz付き同士はUTCへ直して比べる
	a := d.totalMicros()
	b := o.totalMicros()
	if d.tzOffsetMinutes != nil && o.tzOffsetMinutes != nil {
		a.Sub(a, pyInt(int64(*d.tzOffsetMinutes)*60000000))
		b.Sub(b, pyInt(int64(*o.tzOffsetMinutes)*60000000))
	} else if (d.tzOffsetMinutes == nil) != (o.tzOffsetMinutes == nil) {
		panic(pyExc("TypeError",
			"can't compare offset-naive and offset-aware datetimes"))
	}
	return a.Cmp(b)
}

// 💡 ISO週暦（年・週・曜日）
func (d *pyDateTime) isocalendar() (int, int, int) {
	// 💡 木曜を含む週がその年の第1週
	ordinal := pyDaysFromCivil(d.year, d.month, d.day)
	weekday := d.weekday() // 💡 月曜0
	thursday := ordinal + int64(3-weekday)
	isoYear, _, _ := pyCivilFromDays(thursday)
	jan1 := pyDaysFromCivil(isoYear, 1, 1)
	// 💡 その年の最初の木曜
	jan1Weekday := int(jan1 % 7)
	firstThursday := jan1 + int64((3-jan1Weekday+7)%7)
	week := int((thursday-firstThursday)/7) + 1
	return isoYear, week, weekday + 1
}
func pyDateFromIsoCalendar(year, week, weekday int) *pyDateTime {
	if weekday < 1 || weekday > 7 {
		panic(pyExc("ValueError", "ISO weekday must be in 1..7"))
	}
	jan4 := pyDaysFromCivil(year, 1, 4)
	jan4Weekday := int(jan4 % 7) // 💡 月曜0
	week1Monday := jan4 - int64(jan4Weekday)
	ordinal := week1Monday + int64((week-1)*7+weekday-1)
	y, m, dd := pyCivilFromDays(ordinal)
	result := pyMakeDate(y, m, dd)
	isoYear, isoWeek, _ := result.isocalendar()
	if isoYear != year || isoWeek != week {
		panic(pyExc("ValueError", fmt.Sprintf(
			"Invalid ISO calendar date: %d-W%02d-%d", year, week, weekday)))
	}
	return result
}

// 💡 strftime（Cロケール相当の英語表記）
var pyWeekdayNames = []string{"Monday", "Tuesday", "Wednesday",
	"Thursday", "Friday", "Saturday", "Sunday"}
var pyMonthNames = []string{"January", "February", "March", "April",
	"May", "June", "July", "August", "September", "October",
	"November", "December"}

func (d *pyDateTime) strftime(format string) string {
	var b strings.Builder
	runes := []rune(format)
	for i := 0; i < len(runes); i++ {
		if runes[i] != '%' || i+1 >= len(runes) {
			b.WriteRune(runes[i])
			continue
		}
		i++
		// 💡 %-d / %_d / %0d のような修飾子
		pad := byte(0)
		if runes[i] == '-' || runes[i] == '_' || runes[i] == '0' {
			pad = byte(runes[i])
			i++
			if i >= len(runes) {
				b.WriteByte('%')
				break
			}
		}
		num := func(v, width int) string {
			s := fmt.Sprintf("%d", v)
			if pad == '-' {
				return s
			}
			fill := "0"
			if pad == '_' {
				fill = " "
			}
			for len(s) < width {
				s = fill + s
			}
			return s
		}
		weekday := d.weekday()
		yday := int(pyDaysFromCivil(d.year, d.month, d.day) -
			pyDaysFromCivil(d.year, 1, 1) + 1)
		isoYear, isoWeek, isoWeekday := d.isocalendar()
		hour12 := d.hour % 12
		if hour12 == 0 {
			hour12 = 12
		}
		switch runes[i] {
		case '%':
			b.WriteByte('%')
		case 'Y':
			b.WriteString(num(d.year, 4))
		case 'y':
			b.WriteString(num(d.year%100, 2))
		case 'm':
			b.WriteString(num(d.month, 2))
		case 'd':
			b.WriteString(num(d.day, 2))
		case 'e':
			b.WriteString(fmt.Sprintf("%2d", d.day))
		case 'H':
			b.WriteString(num(d.hour, 2))
		case 'I':
			b.WriteString(num(hour12, 2))
		case 'M':
			b.WriteString(num(d.minute, 2))
		case 'S':
			b.WriteString(num(d.second, 2))
		case 'f':
			b.WriteString(fmt.Sprintf("%06d", d.microsecond))
		case 'p':
			if d.hour < 12 {
				b.WriteString("AM")
			} else {
				b.WriteString("PM")
			}
		case 'A':
			b.WriteString(pyWeekdayNames[weekday])
		case 'a':
			b.WriteString(pyWeekdayNames[weekday][:3])
		case 'B':
			b.WriteString(pyMonthNames[d.month-1])
		case 'b', 'h':
			b.WriteString(pyMonthNames[d.month-1][:3])
		case 'j':
			b.WriteString(num(yday, 3))
		case 'U':
			// 💡 日曜始まりの週番号
			b.WriteString(num((yday+6-int((weekday+1)%7))/7, 2))
		case 'W':
			b.WriteString(num((yday+6-weekday)/7, 2))
		case 'V':
			b.WriteString(num(isoWeek, 2))
		case 'G':
			b.WriteString(num(isoYear, 4))
		case 'g':
			b.WriteString(num(isoYear%100, 2))
		case 'u':
			b.WriteString(num(isoWeekday, 1))
		case 'w':
			b.WriteString(num((weekday+1)%7, 1))
		case 'z':
			if d.tzOffsetMinutes != nil {
				off := *d.tzOffsetMinutes
				sign := "+"
				if off < 0 {
					sign = "-"
					off = -off
				}
				b.WriteString(fmt.Sprintf("%s%02d%02d", sign, off/60, off%60))
			}
		case 'Z':
			// 💡 tz名は持たないため空
		case 'c':
			b.WriteString(d.strftime("%a %b %e %H:%M:%S %Y"))
		case 'x':
			b.WriteString(d.strftime("%m/%d/%y"))
		case 'X':
			b.WriteString(d.strftime("%H:%M:%S"))
		default:
			b.WriteByte('%')
			b.WriteRune(runes[i])
		}
	}
	return b.String()
}

// 📌 timedelta
func pyMakeDelta(days, seconds, micros int64) *pyDelta {
	total := (days*86400 + seconds) * 1000000
	return &pyDelta{micros: pyInt(total + micros)}
}
func (d *pyDelta) days() int64 {
	q, _ := pyFloorDivMod(d.micros, pyInt(86400*1000000))
	return q.Int64()
}
func (d *pyDelta) secondsPart() int64 {
	_, r := pyFloorDivMod(d.micros, pyInt(86400*1000000))
	return r.Int64() / 1000000
}
func (d *pyDelta) microsPart() int64 {
	_, r := pyFloorDivMod(d.micros, pyInt(86400*1000000))
	return r.Int64() % 1000000
}
func (d *pyDelta) String() string {
	days := d.days()
	secs := d.secondsPart()
	micros := d.microsPart()
	var parts []string
	if days != 0 {
		unit := "days"
		if days == 1 || days == -1 {
			unit = "day"
		}
		parts = append(parts, fmt.Sprintf("%d %s", days, unit))
	}
	h, m, s := secs/3600, (secs%3600)/60, secs%60
	timePart := fmt.Sprintf("%d:%02d:%02d", h, m, s)
	if micros != 0 {
		timePart += fmt.Sprintf(".%06d", micros)
	}
	parts = append(parts, timePart)
	return strings.Join(parts, ", ")
}
func (d *pyDelta) repr() string {
	return fmt.Sprintf("datetime.timedelta(days=%d, seconds=%d, microseconds=%d)",
		d.days(), d.secondsPart(), d.microsPart())
}

// 📌 特殊な二項演算（日時・期間・Decimal・Path）
func pySpecialBinOp(op string, a, b any) (any, bool) {
	// 💡 Decimal
	if da, ok := a.(*pyDecimal); ok {
		if db, ok := b.(*pyDecimal); ok {
			switch op {
			case "+":
				return da.add(db), true
			case "-":
				return da.sub(db), true
			case "*":
				return da.mul(db), true
			case "/":
				return da.div(db), true
			}
		}
		if pyIsInt(b) {
			db := pyDecimalFromInt(pyToBig(b))
			switch op {
			case "+":
				return da.add(db), true
			case "-":
				return da.sub(db), true
			case "*":
				return da.mul(db), true
			case "/":
				return da.div(db), true
			}
		}
	}
	if db, ok := b.(*pyDecimal); ok && pyIsInt(a) {
		da := pyDecimalFromInt(pyToBig(a))
		switch op {
		case "+":
			return da.add(db), true
		case "-":
			return da.sub(db), true
		case "*":
			return da.mul(db), true
		case "/":
			return da.div(db), true
		}
	}
	// 💡 日時と期間
	if dt, ok := a.(*pyDateTime); ok {
		if delta, ok := b.(*pyDelta); ok {
			switch op {
			case "+":
				return pyDateTimeFromMicros(
					new(big.Int).Add(dt.totalMicros(), delta.micros),
					dt.dateOnly), true
			case "-":
				return pyDateTimeFromMicros(
					new(big.Int).Sub(dt.totalMicros(), delta.micros),
					dt.dateOnly), true
			}
		}
		if other, ok := b.(*pyDateTime); ok && op == "-" {
			if dt.dateOnly != other.dateOnly {
				panic(pyExc("TypeError",
					"unsupported operand type(s) for -: 'datetime.datetime' and 'datetime.date'"))
			}
			return &pyDelta{micros: new(big.Int).Sub(
				dt.totalMicros(), other.totalMicros())}, true
		}
	}
	if delta, ok := a.(*pyDelta); ok {
		if dt, ok := b.(*pyDateTime); ok && op == "+" {
			return pyDateTimeFromMicros(
				new(big.Int).Add(dt.totalMicros(), delta.micros),
				dt.dateOnly), true
		}
		if other, ok := b.(*pyDelta); ok {
			switch op {
			case "+":
				return &pyDelta{micros: new(big.Int).Add(
					delta.micros, other.micros)}, true
			case "-":
				return &pyDelta{micros: new(big.Int).Sub(
					delta.micros, other.micros)}, true
			case "/":
				if other.micros.Sign() == 0 {
					panic(pyExc("ZeroDivisionError",
						"division by zero"))
				}
				r := new(big.Rat).SetFrac(delta.micros, other.micros)
				f, _ := r.Float64()
				return f, true
			case "//":
				if other.micros.Sign() == 0 {
					panic(pyExc("ZeroDivisionError",
						"integer division or modulo by zero"))
				}
				q, _ := pyFloorDivMod(delta.micros, other.micros)
				return q, true
			case "%":
				if other.micros.Sign() == 0 {
					panic(pyExc("ZeroDivisionError",
						"integer division or modulo by zero"))
				}
				_, r := pyFloorDivMod(delta.micros, other.micros)
				return &pyDelta{micros: r}, true
			}
		}
		if pyIsNumber(b) && op == "*" {
			f := pyToFloat(b)
			micros := new(big.Float).SetInt(delta.micros)
			micros.Mul(micros, big.NewFloat(f))
			rounded, _ := micros.Int(nil)
			return &pyDelta{micros: rounded}, true
		}
		if pyIsNumber(b) && op == "/" {
			f := pyToFloat(b)
			if f == 0 {
				panic(pyExc("ZeroDivisionError", "division by zero"))
			}
			micros := new(big.Float).SetInt(delta.micros)
			micros.Quo(micros, big.NewFloat(f))
			rounded, _ := micros.Int(nil)
			return &pyDelta{micros: rounded}, true
		}
	}
	if pyIsNumber(a) && op == "*" {
		if delta, ok := b.(*pyDelta); ok {
			return pySpecialBinOp(op, delta, a)
		}
	}
	// 💡 Pathの結合
	if p, ok := a.(*pyPath); ok && op == "/" {
		switch other := b.(type) {
		case string:
			return pyPathJoin(p, other), true
		case *pyPath:
			return pyPathJoin(p, other.s), true
		}
	}
	return nil, false
}

// 💡 現在時刻（ローカル）
func pyNowDateTime() *pyDateTime {
	t := time.Now()
	return &pyDateTime{year: t.Year(), month: int(t.Month()),
		day: t.Day(), hour: t.Hour(), minute: t.Minute(),
		second: t.Second(), microsecond: t.Nanosecond() / 1000}
}
func pyDateTimeFromTimestamp(ts float64) *pyDateTime {
	sec := int64(ts)
	nano := int64((ts - float64(sec)) * 1e9)
	t := time.Unix(sec, nano).Local()
	return &pyDateTime{year: t.Year(), month: int(t.Month()),
		day: t.Day(), hour: t.Hour(), minute: t.Minute(),
		second: t.Second(), microsecond: t.Nanosecond() / 1000}
}
