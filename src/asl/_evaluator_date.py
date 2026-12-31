# 📅 日付と時刻の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import datetime

from ._evaluator_common import (
    _DATE_TEXT,
    _LIST_RESULT_LIMIT,
    _TIME_TEXT,
    _WEEKDAY_NAMES,
    AslRuntimeError,
)


class _DateMixin:
    """📅 日付と時刻の組み込み。Evaluator のミックスインとして使う。"""

    def _date_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📅 日付・時刻は文字列で表す。日付は "2026-12-23"、日時は
        # "2026-12-23 13:05:09"。today / now はローカル時刻を返し、
        # 取得先（clock）は評価器へ差し込めるのでテストで固定できる。
        if name == "today":
            return self._current_moment().date().isoformat()
        if name == "now":
            return self._format_moment(self._current_moment())
        if name in ("date", "datetime"):
            labels = ("年", "月", "日", "時", "分", "秒")
            parts = [
                self._require_integer(value, line, name, label)
                for value, label in zip(values, labels, strict=False)
            ]
            moment = self._make_moment(parts, line, name)
            if name == "date":
                return moment.date().isoformat()
            return self._format_moment(moment)
        if name in (
            "year",
            "month",
            "day",
            "hour",
            "minute",
            "second",
            "weekday",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            if name == "weekday":
                return _WEEKDAY_NAMES[moment.weekday()]
            return getattr(moment, name)
        if name in ("add_months", "add_years"):
            moment, has_time = self._parse_moment(values[0], line, name)
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            months = amount if name == "add_months" else amount * 12
            shifted = self._shift_months(moment, months)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 📅 日付だけの入力は日付のまま、日時入力は日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "add_days",
            "add_weeks",
            "add_hours",
            "add_minutes",
            "add_seconds",
        ):
            moment, has_time = self._parse_moment(values[0], line, name)
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            unit = name.removeprefix("add_")
            try:
                shifted = moment + datetime.timedelta(**{unit: amount})
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                ) from None
            # 📅 日付だけの入力へ日を足したら日付のまま返し、時刻を
            # 足したときや日時入力のときは日時で返す。
            if has_time or unit not in ("days", "weeks"):
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in ("months_between", "years_between"):
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 日付部分だけを見て、まるごとの月・年の数を数える
            # （時刻は見ない。days_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            if name == "months_between":
                return months
            # 📅 年は月を 12 で割って切り捨てる（負の向きも同じ）。
            return months // 12 if months >= 0 else -(-months // 12)
        if name in (
            "weekday_number",
            "is_weekend",
            "is_leap_year",
            "days_in_month",
            "start_of_month",
            "end_of_month",
        ):
            moment, has_time = self._parse_moment(values[0], line, name)
            if name == "weekday_number":
                # 📅 月曜を 1、日曜を 7 とする（ISO の曜日番号）。
                return moment.isoweekday()
            if name == "is_weekend":
                return moment.weekday() >= 5
            if name == "is_leap_year":
                return self._is_leap_year(moment.year)
            if name == "days_in_month":
                return self._days_in_month(moment.year, moment.month)
            if name == "start_of_month":
                shifted = moment.replace(day=1)
            else:
                shifted = moment.replace(
                    day=self._days_in_month(moment.year, moment.month)
                )
            # 📅 日付だけの入力は日付のまま、日時入力は時刻を
            # 保ったまま日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "weekday_short",
            "is_weekday",
            "day_of_year",
            "week_of_year",
            "quarter",
            "date_text",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            if name == "weekday_short":
                # 📅 曜日を 1 文字で返す（月・火・…・日）。
                return _WEEKDAY_NAMES[moment.weekday()][0]
            if name == "is_weekday":
                # 📅 平日は月曜から金曜（is_weekend の反対）。
                return moment.weekday() < 5
            if name == "day_of_year":
                # 📅 年の初めから数えた通日（1 月 1 日が 1）。
                return moment.timetuple().tm_yday
            if name == "week_of_year":
                # 📅 ISO 週番号（月曜始まり）。年初・年末は
                # 前年・翌年の週に属することがある。
                return moment.isocalendar()[1]
            if name == "quarter":
                # 📅 四半期（1〜3 月が 1、10〜12 月が 4）。
                return (moment.month - 1) // 3 + 1
            # 📅 date_text は日本語の日付表記（時刻は見ない）。
            return (
                f"{moment.year}年{moment.month}月{moment.day}日"
                f"（{_WEEKDAY_NAMES[moment.weekday()]}）"
            )
        if name in (
            "start_of_week",
            "end_of_week",
            "start_of_year",
            "end_of_year",
        ):
            moment, has_time = self._parse_moment(values[0], line, name)
            if name in ("start_of_week", "end_of_week"):
                # 📅 週は月曜始まり・日曜終わり
                # （weekday_number と同じ流儀）。
                offset = moment.weekday()
                if name == "end_of_week":
                    offset -= 6
                try:
                    shifted = moment - datetime.timedelta(days=offset)
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が日付の範囲を"
                        "超えました"
                    ) from None
            elif name == "start_of_year":
                shifted = moment.replace(month=1, day=1)
            else:
                shifted = moment.replace(month=12, day=31)
            # 📅 日付だけの入力は日付のまま、日時入力は時刻を
            # 保ったまま日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "minutes_between",
            "hours_between",
            "weeks_between",
            "business_days_between",
        ):
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            if name == "weeks_between":
                # 📅 日付部分だけの差を週に直す（時刻は見ない。
                # まるごとでない週は 0 の側へ切り捨てる）。
                days = (end.date() - start.date()).days
                weeks = abs(days) // 7
                return -weeks if days < 0 else weeks
            if name == "business_days_between":
                return self._business_days_between(
                    start.date(), end.date()
                )
            # 📅 分・時間は秒の差からまるごとの数を数える
            # （0 の側へ切り捨てる。日付だけの入力は 0 時）。
            difference = end - start
            seconds = difference.days * 86400 + difference.seconds
            unit = 60 if name == "minutes_between" else 3600
            whole = abs(seconds) // unit
            return -whole if seconds < 0 else whole
        if name == "add_business_days":
            moment, has_time = self._parse_moment(values[0], line, name)
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            shifted = self._shift_business_days(moment, amount)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 📅 日付だけの入力は日付のまま、日時入力は時刻を
            # 保ったまま日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "duration_text":
            seconds = self._require_integer(
                values[0], line, name, "秒数"
            )
            return self._duration_text(seconds)
        if name in ("is_valid_date", "is_valid_datetime"):
            # 📅 形として読めるかだけを返す（is_valid_json と同じ
            # 流儀で、文字列でない引数はエラー）。日付だけの形と
            # 時刻つきの形は区別する。前後の空白は許す。
            text = self._require_string(values[0], line, name)
            matched = _DATE_TEXT.fullmatch(text.strip())
            if matched is None:
                return False
            if (matched.groups()[3] is not None) != (
                name == "is_valid_datetime"
            ):
                return False
            try:
                self._parse_moment(text, line, name)
            except AslRuntimeError:
                return False
            return True
        if name in ("is_before", "is_after", "is_same_day"):
            first, _ = self._parse_moment(values[0], line, name)
            second, _ = self._parse_moment(values[1], line, name)
            if name == "is_same_day":
                # 📅 同じ日かどうかは日付部分だけを見る。
                return first.date() == second.date()
            # 📅 前後は時刻まで比べる（日付だけの入力は 0 時。
            # 同じ時刻は前でも後でもない）。
            if name == "is_before":
                return first < second
            return first > second
        if name in ("is_between_dates", "clamp_date"):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            lower, lower_has_time = self._parse_moment(
                values[1], line, name
            )
            upper, upper_has_time = self._parse_moment(
                values[2], line, name
            )
            if lower > upper:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は上限以下で"
                    "書いてください"
                )
            if name == "is_between_dates":
                # 📅 両端を含む（数値の between と同じ流儀）。
                return lower <= moment <= upper
            # 📅 範囲への寄せは、選ばれた側の形のまま返す
            # （数値の clamp が下限・上限そのものを返すのと
            # 同じ流儀。時刻つきの下限へ寄せたら時刻も残る）。
            if moment < lower:
                chosen, chosen_has_time = lower, lower_has_time
            elif moment > upper:
                chosen, chosen_has_time = upper, upper_has_time
            else:
                chosen, chosen_has_time = moment, has_time
            if chosen_has_time:
                return self._format_moment(chosen)
            return chosen.date().isoformat()
        if name == "date_range":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 日付部分だけを見て、両端を含む日付の並びを返す
            # （時刻は見ない）。開始が終了より後なら空のリスト。
            count = (end.date() - start.date()).days + 1
            if count <= 0:
                return []
            if count > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: date_range の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            first_day = start.date()
            return [
                (
                    first_day + datetime.timedelta(days=offset)
                ).isoformat()
                for offset in range(count)
            ]
        if name == "nth_weekday_of_month":
            year = self._require_integer(values[0], line, name, "年")
            month = self._require_integer(
                values[1], line, name, "月"
            )
            weekday = self._require_integer(
                values[2], line, name, "曜日番号"
            )
            nth = self._require_integer(
                values[3], line, name, "何番目か"
            )
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: nth_weekday_of_month の曜日番号は"
                    "月曜が 1、日曜が 7 の範囲で書いてください"
                )
            if nth == 0 or not -5 <= nth <= 5:
                raise AslRuntimeError(
                    f"line {line}: nth_weekday_of_month の何番目かは"
                    "1 から 5、または末尾から数える -1 から -5 で"
                    "書いてください"
                )
            # 📅 年・月の範囲は date と同じ決まりで確かめる。
            first = self._make_moment(
                [year, month, 1], line, name
            ).date()
            month_days = self._days_in_month(year, month)
            matches = [
                day
                for day in range(1, month_days + 1)
                if first.replace(day=day).isoweekday() == weekday
            ]
            index = nth - 1 if nth > 0 else len(matches) + nth
            if not 0 <= index < len(matches):
                raise AslRuntimeError(
                    f"line {line}: nth_weekday_of_month のその曜日は"
                    "その月にありません"
                )
            return first.replace(day=matches[index]).isoformat()
        if name in ("start_of_quarter", "end_of_quarter"):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            # 📅 四半期は 1〜3 月・4〜6 月・7〜9 月・10〜12 月
            # （quarter と同じ流儀）。
            first_month = (moment.month - 1) // 3 * 3 + 1
            if name == "start_of_quarter":
                shifted = moment.replace(month=first_month, day=1)
            else:
                last_month = first_month + 2
                shifted = moment.replace(
                    month=last_month,
                    day=self._days_in_month(moment.year, last_month),
                )
            # 📅 日付だけの入力は日付のまま、日時入力は時刻を
            # 保ったまま日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "age_on":
            birth, _ = self._parse_moment(values[0], line, name)
            on, _ = self._parse_moment(values[1], line, name)
            # 📅 満年齢は日付部分だけを見る（時刻は見ない）。
            # 2 月 29 日生まれは、うるう年でない年は 3 月 1 日に
            # 年を取るものとして数える。
            if on.date() < birth.date():
                raise AslRuntimeError(
                    f"line {line}: age_on の対象日は誕生日以降で"
                    "書いてください"
                )
            age = on.year - birth.year
            if (on.month, on.day) < (birth.month, birth.day):
                age -= 1
            return age
        if name == "month_calendar":
            year = self._require_integer(values[0], line, name, "年")
            month = self._require_integer(
                values[1], line, name, "月"
            )
            # 📅 年・月の範囲は date と同じ決まりで確かめる。
            first = self._make_moment(
                [year, month, 1], line, name
            ).date()
            # 📅 週は月曜始まり・日曜終わり（weekday_number と
            # 同じ流儀）。月の外の日は 0 で埋める。
            cells = [0] * first.weekday() + list(
                range(1, self._days_in_month(year, month) + 1)
            )
            while len(cells) % 7:
                cells.append(0)
            return [
                cells[index : index + 7]
                for index in range(0, len(cells), 7)
            ]
        if name == "days_in_year":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 うるう年は 366 日、それ以外は 365 日。
            return 366 if self._is_leap_year(moment.year) else 365
        if name in ("next_weekday", "prev_weekday"):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            weekday = self._require_integer(
                values[1], line, name, "曜日番号"
            )
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: {name} の曜日番号は"
                    "月曜が 1、日曜が 7 の範囲で書いてください"
                )
            # 📅 その日自身は含めない（同じ曜日なら 7 日先・
            # 7 日前）。日付だけの入力は日付のまま、日時入力は
            # 時刻を保ったまま日時で返す。
            if name == "next_weekday":
                offset = (weekday - moment.isoweekday()) % 7 or 7
            else:
                offset = -((moment.isoweekday() - weekday) % 7 or 7)
            try:
                shifted = moment + datetime.timedelta(days=offset)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                ) from None
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in ("fiscal_year", "fiscal_quarter"):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年度は 4 月始まり・翌年 3 月終わり。年度の
            # 四半期は 4〜6 月が 1、1〜3 月が 4。
            if name == "fiscal_year":
                return (
                    moment.year
                    if moment.month >= 4
                    else moment.year - 1
                )
            return (moment.month - 4) % 12 // 3 + 1
        if name == "japanese_era":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 元号は改元の日から切り替える。1 年目は元年と
            # 書く。明治より前は知らせて止める。
            day = moment.date()
            for era, start in (
                ("令和", datetime.date(2019, 5, 1)),
                ("平成", datetime.date(1989, 1, 8)),
                ("昭和", datetime.date(1926, 12, 25)),
                ("大正", datetime.date(1912, 7, 30)),
                ("明治", datetime.date(1868, 9, 8)),
            ):
                if day >= start:
                    era_year = day.year - start.year + 1
                    label = "元" if era_year == 1 else str(era_year)
                    return f"{era}{label}年"
            raise AslRuntimeError(
                f"line {line}: japanese_era は明治"
                "（1868-09-08）以降の日付で書いてください"
            )
        if name == "eto":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 干支は年の初めで切り替える（立春は見ない）。
            index = (moment.year - 4) % 60
            return (
                "甲乙丙丁戊己庚辛壬癸"[index % 10]
                + "子丑寅卯辰巳午未申酉戌亥"[index % 12]
            )
        if name == "zodiac_sign":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 星座は月日の境目で切り替える（一般的な区切り）。
            bounds = (
                (1, 20, "水瓶座"),
                (2, 19, "魚座"),
                (3, 21, "牡羊座"),
                (4, 20, "牡牛座"),
                (5, 21, "双子座"),
                (6, 22, "蟹座"),
                (7, 23, "獅子座"),
                (8, 23, "乙女座"),
                (9, 23, "天秤座"),
                (10, 24, "蠍座"),
                (11, 23, "射手座"),
                (12, 22, "山羊座"),
            )
            sign = "山羊座"
            for month, day, label in bounds:
                if (moment.month, moment.day) >= (month, day):
                    sign = label
            return sign
        if name == "season":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 季節は月で分ける（3〜5 月が春、12〜2 月が冬）。
            return ("冬", "春", "夏", "秋")[
                moment.month % 12 // 3
            ]
        if name == "relative_day_text":
            moment, _ = self._parse_moment(values[0], line, name)
            base, _ = self._parse_moment(values[1], line, name)
            # 📅 基準日からの日付部分の差で言い分ける
            # （時刻は見ない）。
            difference = (moment.date() - base.date()).days
            labels = {
                -2: "一昨日",
                -1: "昨日",
                0: "今日",
                1: "明日",
                2: "明後日",
            }
            if difference in labels:
                return labels[difference]
            if difference > 0:
                return f"{difference}日後"
            return f"{-difference}日前"
        if name == "overlap_days":
            moments = [
                self._parse_moment(value, line, name)[0].date()
                for value in values
            ]
            first_start, first_end, second_start, second_end = (
                moments
            )
            if first_start > first_end or second_start > second_end:
                raise AslRuntimeError(
                    f"line {line}: overlap_days の開始は終了以下で"
                    "書いてください"
                )
            # 📅 両端を含む期間同士の重なりを日数で返す
            # （時刻は見ない。重ならなければ 0）。
            overlap_start = max(first_start, second_start)
            overlap_end = min(first_end, second_end)
            if overlap_start > overlap_end:
                return 0
            return (overlap_end - overlap_start).days + 1
        if name == "month_range":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 両端の月を含む「年-月」の並びを返す
            # （日と時刻は見ない）。開始の月が終了の月より
            # 後なら空のリスト。
            first_index = start.year * 12 + start.month - 1
            last_index = end.year * 12 + end.month - 1
            return [
                f"{index // 12:04d}-{index % 12 + 1:02d}"
                for index in range(first_index, last_index + 1)
            ]
        if name == "is_valid_time":
            # 📅 時刻だけの形（時:分、または時:分:秒）かを見る。
            # 文字列でない引数はエラー、形が違えば false。
            value = self._require_string(values[0], line, name)
            matched = _TIME_TEXT.fullmatch(value.strip())
            if matched is None:
                return False
            hour, minute, second = (
                int(group) if group is not None else 0
                for group in matched.groups()
            )
            return hour <= 23 and minute <= 59 and second <= 59
        if name in ("time_of_day", "seconds_since_midnight"):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 日付だけの入力はその日の 0 時として扱う。
            if name == "time_of_day":
                return moment.strftime("%H:%M:%S")
            return (
                moment.hour * 3600
                + moment.minute * 60
                + moment.second
            )
        if name in ("is_same_month", "is_same_year"):
            first, _ = self._parse_moment(values[0], line, name)
            second, _ = self._parse_moment(values[1], line, name)
            # 📅 時刻は見ず、日付部分の年（と月）だけを比べる。
            if name == "is_same_year":
                return first.year == second.year
            return (first.year, first.month) == (
                second.year,
                second.month,
            )
        if name == "half_year":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 1〜6 月が上半期（1）、7〜12 月が下半期（2）。
            return 1 if moment.month <= 6 else 2
        if name in ("start_of_fiscal_year", "end_of_fiscal_year"):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            # 📅 年度は 4 月始まり・翌年 3 月終わり
            # （fiscal_year と同じ流儀）。日付だけの入力は
            # 日付のまま、日時入力は時刻を保つ。
            fiscal = (
                moment.year
                if moment.month >= 4
                else moment.year - 1
            )
            if name == "start_of_fiscal_year":
                if fiscal < 1:
                    raise AslRuntimeError(
                        f"line {line}: start_of_fiscal_year の"
                        "結果が日付の範囲を超えました"
                    )
                shifted = moment.replace(
                    year=fiscal, month=4, day=1
                )
            else:
                if fiscal + 1 > 9999:
                    raise AslRuntimeError(
                        f"line {line}: end_of_fiscal_year の"
                        "結果が日付の範囲を超えました"
                    )
                shifted = moment.replace(
                    year=fiscal + 1, month=3, day=31
                )
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "weekday_count_in_month",
            "business_days_in_month",
        ):
            year = self._require_integer(values[0], line, name, "年")
            month = self._require_integer(
                values[1], line, name, "月"
            )
            # 📅 年・月の範囲は date と同じ決まりで確かめる。
            first = self._make_moment(
                [year, month, 1], line, name
            ).date()
            month_days = self._days_in_month(year, month)
            if name == "business_days_in_month":
                # 📅 土日を除く日数（祝日は見ない）。
                return sum(
                    1
                    for day in range(1, month_days + 1)
                    if first.replace(day=day).weekday() < 5
                )
            weekday = self._require_integer(
                values[2], line, name, "曜日番号"
            )
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: weekday_count_in_month の"
                    "曜日番号は月曜が 1、日曜が 7 の範囲で"
                    "書いてください"
                )
            return sum(
                1
                for day in range(1, month_days + 1)
                if first.replace(day=day).isoweekday() == weekday
            )
        if name in (
            "days_remaining_in_month",
            "days_remaining_in_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 その日自身は数えず、月末・年末までの日数を
            # 返す（月末・年末その日は 0。時刻は見ない）。
            if name == "days_remaining_in_month":
                return (
                    self._days_in_month(moment.year, moment.month)
                    - moment.day
                )
            return (
                366 if self._is_leap_year(moment.year) else 365
            ) - moment.timetuple().tm_yday
        if name == "iso_week_text":
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 ISO 週表記（年-W週-曜日番号）。年の境目では
            # ISO の年が暦の年とずれることがある。
            iso = moment.date().isocalendar()
            return f"{iso[0]:04d}-W{iso[1]:02d}-{iso[2]}"
        if name in (
            "is_same_week",
            "is_same_quarter",
            "is_same_fiscal_year",
        ):
            first, _ = self._parse_moment(values[0], line, name)
            second, _ = self._parse_moment(values[1], line, name)
            # 📅 時刻は見ない。週は月曜始まり・日曜終わり
            # （start_of_week と同じ流儀）、四半期は暦の
            # 3 か月、年度は 4 月始まりで比べる。
            if name == "is_same_week":
                return (
                    first.date()
                    - datetime.timedelta(days=first.weekday())
                ) == (
                    second.date()
                    - datetime.timedelta(days=second.weekday())
                )
            if name == "is_same_quarter":
                return (first.year, (first.month - 1) // 3) == (
                    second.year,
                    (second.month - 1) // 3,
                )
            return (
                first.year if first.month >= 4 else first.year - 1
            ) == (
                second.year if second.month >= 4 else second.year - 1
            )
        if name in ("start_of_half_year", "end_of_half_year"):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            # 📅 半期は 1〜6 月と 7〜12 月（half_year と同じ
            # 流儀）。日付だけの入力は日付のまま、日時入力は
            # 時刻を保ったまま日時で返す。
            if name == "start_of_half_year":
                shifted = moment.replace(
                    month=1 if moment.month <= 6 else 7, day=1
                )
            elif moment.month <= 6:
                shifted = moment.replace(month=6, day=30)
            else:
                shifted = moment.replace(month=12, day=31)
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "days_in_quarter",
            "days_remaining_in_quarter",
            "days_remaining_in_fiscal_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 四半期の日数はその 3 か月の合計。残り日数は
            # その日自身を数えず、終わりの日は 0（時刻は
            # 見ない。年度は 4 月始まり・翌年 3 月終わり）。
            if name == "days_remaining_in_fiscal_year":
                fiscal = (
                    moment.year
                    if moment.month >= 4
                    else moment.year - 1
                )
                if fiscal + 1 > 9999:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が日付の範囲を"
                        "超えました"
                    )
                end = datetime.date(fiscal + 1, 3, 31)
                return (end - moment.date()).days
            first_month = (moment.month - 1) // 3 * 3 + 1
            if name == "days_in_quarter":
                return sum(
                    self._days_in_month(moment.year, month)
                    for month in range(
                        first_month, first_month + 3
                    )
                )
            last_month = first_month + 2
            end = datetime.date(
                moment.year,
                last_month,
                self._days_in_month(moment.year, last_month),
            )
            return (end - moment.date()).days
        if name in (
            "business_days_in_year",
            "weekend_days_in_month",
            "weekend_days_in_year",
        ):
            year = self._require_integer(values[0], line, name, "年")
            if name == "weekend_days_in_month":
                month = self._require_integer(
                    values[1], line, name, "月"
                )
                # 📅 年・月の範囲は date と同じ決まりで確かめる。
                first = self._make_moment(
                    [year, month, 1], line, name
                ).date()
                return sum(
                    1
                    for day in range(
                        1, self._days_in_month(year, month) + 1
                    )
                    if first.replace(day=day).weekday() >= 5
                )
            # 📅 年の範囲は date と同じ決まりで確かめる。
            # 営業日は土日を除く日数、週末は土日の日数
            # （祝日は見ない）。
            first = self._make_moment([year, 1, 1], line, name).date()
            year_days = 366 if self._is_leap_year(year) else 365
            weekend = sum(
                1
                for offset in range(year_days)
                if (
                    first + datetime.timedelta(days=offset)
                ).weekday()
                >= 5
            )
            if name == "weekend_days_in_year":
                return weekend
            return year_days - weekend
        if name == "date_from_day_of_year":
            year = self._require_integer(values[0], line, name, "年")
            ordinal = self._require_integer(
                values[1], line, name, "年内の通日"
            )
            # 📅 年の範囲は date と同じ決まりで確かめる。
            # 通日は 1 月 1 日が 1（day_of_year の逆向き）。
            first = self._make_moment([year, 1, 1], line, name).date()
            year_days = 366 if self._is_leap_year(year) else 365
            if not 1 <= ordinal <= year_days:
                raise AslRuntimeError(
                    f"line {line}: date_from_day_of_year の"
                    f"年内の通日は 1 から {year_days} の範囲で"
                    "書いてください"
                )
            return (
                first + datetime.timedelta(days=ordinal - 1)
            ).isoformat()
        if name == "time_from_seconds":
            seconds = self._require_integer(
                values[0], line, name, "秒数"
            )
            # 📅 その日の 0 時からの秒数を「時:分:秒」に直す
            # （seconds_since_midnight の逆向き）。
            if not 0 <= seconds <= 86399:
                raise AslRuntimeError(
                    f"line {line}: time_from_seconds の秒数は"
                    "0 から 86399 の範囲で書いてください"
                )
            hour, rest = divmod(seconds, 3600)
            minute, second = divmod(rest, 60)
            return f"{hour:02d}:{minute:02d}:{second:02d}"
        if name in (
            "is_same_half_year",
            "is_same_fiscal_quarter",
        ):
            first, _ = self._parse_moment(values[0], line, name)
            second, _ = self._parse_moment(values[1], line, name)
            # 📅 時刻は見ない。半期は 1〜6 月と 7〜12 月
            # （half_year と同じ流儀）、年度の四半期は
            # 4 月始まり（fiscal_quarter と同じ流儀）で比べる。
            if name == "is_same_half_year":
                return (
                    first.year,
                    1 if first.month <= 6 else 2,
                ) == (
                    second.year,
                    1 if second.month <= 6 else 2,
                )
            return (
                first.year if first.month >= 4 else first.year - 1,
                (first.month - 4) % 12 // 3,
            ) == (
                second.year if second.month >= 4 else second.year - 1,
                (second.month - 4) % 12 // 3,
            )
        if name in (
            "is_first_day_of_month",
            "is_last_day_of_month",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 時刻は見ず、日付部分が月の初めか終わりかを見る。
            if name == "is_first_day_of_month":
                return moment.day == 1
            return moment.day == self._days_in_month(
                moment.year, moment.month
            )
        if name == "add_quarters":
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            # 📅 四半期は 3 か月として足し、足した先にその日が
            # 無ければ月末へ寄せる（add_months と同じ流儀）。
            shifted = self._shift_months(moment, amount * 3)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 📅 日付だけの入力は日付のまま、日時入力は日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "quarters_between":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 日付部分だけを見て、まるごとの月数を 3 で割る
            # （時刻は見ない。まるごとでない四半期は 0 の側へ
            # 切り捨てる。years_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            return months // 3 if months >= 0 else -(-months // 3)
        if name in (
            "days_in_half_year",
            "days_remaining_in_half_year",
            "days_in_fiscal_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 半期は 1〜6 月と 7〜12 月（half_year と同じ
            # 流儀）。残り日数はその日自身を数えず、終わりの
            # 日は 0（時刻は見ない）。
            if name == "days_in_fiscal_year":
                # 📅 年度は 4 月始まり・翌年 3 月終わりで、含む
                # 2 月は翌年のもの。日付の範囲の端でも日数だけは
                # 数えられるので、そのまま返す。
                fiscal = (
                    moment.year
                    if moment.month >= 4
                    else moment.year - 1
                )
                return (
                    366 if self._is_leap_year(fiscal + 1) else 365
                )
            first_month = 1 if moment.month <= 6 else 7
            if name == "days_in_half_year":
                return sum(
                    self._days_in_month(moment.year, month)
                    for month in range(
                        first_month, first_month + 6
                    )
                )
            end = (
                datetime.date(moment.year, 6, 30)
                if moment.month <= 6
                else datetime.date(moment.year, 12, 31)
            )
            return (end - moment.date()).days
        if name in (
            "business_days_in_quarter",
            "weekend_days_in_quarter",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 四半期は暦の 3 か月（quarter と同じ流儀）。
            # 営業日は土日を除く日数、週末は土日の日数
            # （祝日は見ない。時刻は見ない）。
            first_month = (moment.month - 1) // 3 * 3 + 1
            first = datetime.date(moment.year, first_month, 1)
            quarter_days = sum(
                self._days_in_month(moment.year, month)
                for month in range(first_month, first_month + 3)
            )
            weekend = sum(
                1
                for offset in range(quarter_days)
                if (
                    first + datetime.timedelta(days=offset)
                ).weekday()
                >= 5
            )
            if name == "weekend_days_in_quarter":
                return weekend
            return quarter_days - weekend
        if name == "weekday_count_in_year":
            year = self._require_integer(values[0], line, name, "年")
            weekday = self._require_integer(
                values[1], line, name, "曜日番号"
            )
            # 📅 年の範囲は date と同じ決まりで確かめる。
            first = self._make_moment([year, 1, 1], line, name).date()
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: weekday_count_in_year の"
                    "曜日番号は月曜が 1、日曜が 7 の範囲で"
                    "書いてください"
                )
            # 📅 1 年に同じ曜日は 52 回か 53 回。最初のその曜日
            # から数える（weekday_count_in_month と同じ流儀）。
            offset = (weekday - first.isoweekday()) % 7
            year_days = 366 if self._is_leap_year(year) else 365
            return (year_days - 1 - offset) // 7 + 1
        if name == "date_from_iso_week":
            year = self._require_integer(
                values[0], line, name, "ISO の年"
            )
            week = self._require_integer(
                values[1], line, name, "ISO 週"
            )
            weekday = self._require_integer(
                values[2], line, name, "曜日番号"
            )
            # 📅 年の範囲は date と同じ決まりで確かめる。
            # iso_week_text の逆向きで、年の境目では暦の年が
            # 前後することがある。
            self._make_moment([year, 1, 1], line, name)
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: date_from_iso_week の"
                    "曜日番号は月曜が 1、日曜が 7 の範囲で"
                    "書いてください"
                )
            # 📅 12 月 28 日は必ずその ISO 年の最後の週にある。
            last_week = datetime.date(year, 12, 28).isocalendar()[1]
            if not 1 <= week <= last_week:
                raise AslRuntimeError(
                    f"line {line}: date_from_iso_week の ISO 週は"
                    f"1 から {last_week} の範囲で書いてください"
                )
            try:
                return datetime.date.fromisocalendar(
                    year, week, weekday
                ).isoformat()
            except ValueError:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                ) from None
        if name in (
            "is_first_day_of_year",
            "is_last_day_of_year",
            "days_remaining_in_week",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 時刻は見ない。週は月曜始まり・日曜終わりで、
            # 残り日数はその日自身を数えず、日曜は 0。
            if name == "is_first_day_of_year":
                return (moment.month, moment.day) == (1, 1)
            if name == "is_last_day_of_year":
                return (moment.month, moment.day) == (12, 31)
            return 6 - moment.weekday()
        if name == "is_same_time":
            first, _ = self._parse_moment(values[0], line, name)
            second, _ = self._parse_moment(values[1], line, name)
            # 📅 日付は見ず、時刻部分だけを比べる（日付だけの
            # 入力はその日の 0 時として扱う）。
            return (
                first.hour,
                first.minute,
                first.second,
            ) == (second.hour, second.minute, second.second)
        if name == "add_half_years":
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            # 📅 半期は 6 か月として足し、足した先にその日が
            # 無ければ月末へ寄せる（add_quarters と同じ流儀）。
            shifted = self._shift_months(moment, amount * 6)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 📅 日付だけの入力は日付のまま、日時入力は日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "half_years_between":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 日付部分だけを見て、まるごとの月数を 6 で割る
            # （時刻は見ない。まるごとでない半期は 0 の側へ
            # 切り捨てる。quarters_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            return months // 6 if months >= 0 else -(-months // 6)
        if name in (
            "business_days_in_half_year",
            "weekend_days_in_half_year",
            "business_days_in_fiscal_year",
            "weekend_days_in_fiscal_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 半期は 1〜6 月と 7〜12 月、年度は 4 月始まり・
            # 翌年 3 月終わり。営業日は土日を除く日数、週末は
            # 土日の日数（祝日は見ない。時刻は見ない）。
            if name.endswith("_half_year"):
                first_month = 1 if moment.month <= 6 else 7
                first = datetime.date(
                    moment.year, first_month, 1
                )
                period_days = sum(
                    self._days_in_month(moment.year, month)
                    for month in range(
                        first_month, first_month + 6
                    )
                )
            else:
                fiscal = (
                    moment.year
                    if moment.month >= 4
                    else moment.year - 1
                )
                if fiscal < 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が日付の範囲を"
                        "超えました"
                    )
                first = datetime.date(fiscal, 4, 1)
                period_days = (
                    366 if self._is_leap_year(fiscal + 1) else 365
                )
            weekend = sum(
                1
                for offset in range(period_days)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name.startswith("weekend_"):
                return weekend
            return period_days - weekend
        if name == "weekday_count_in_quarter":
            moment, _ = self._parse_moment(values[0], line, name)
            weekday = self._require_integer(
                values[1], line, name, "曜日番号"
            )
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: weekday_count_in_quarter の"
                    "曜日番号は月曜が 1、日曜が 7 の範囲で"
                    "書いてください"
                )
            # 📅 四半期は暦の 3 か月（quarter と同じ流儀）。
            # 最初のその曜日から数える（時刻は見ない）。
            first_month = (moment.month - 1) // 3 * 3 + 1
            first = datetime.date(moment.year, first_month, 1)
            quarter_days = sum(
                self._days_in_month(moment.year, month)
                for month in range(first_month, first_month + 3)
            )
            offset = (weekday - first.isoweekday()) % 7
            return (quarter_days - 1 - offset) // 7 + 1
        if name in (
            "start_of_fiscal_quarter",
            "end_of_fiscal_quarter",
        ):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            # 📅 年度の四半期は 4〜6 月・7〜9 月・10〜12 月・
            # 翌年 1〜3 月（fiscal_quarter と同じ流儀）。
            # 日付だけの入力は日付のまま、日時入力は時刻を保つ。
            fiscal = (
                moment.year
                if moment.month >= 4
                else moment.year - 1
            )
            quarter_index = (moment.month - 4) % 12 // 3
            start_index = fiscal * 12 + 3 + quarter_index * 3
            if name == "end_of_fiscal_quarter":
                start_index += 2
            year, month = divmod(start_index, 12)
            month += 1
            if year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            day = (
                1
                if name == "start_of_fiscal_quarter"
                else self._days_in_month(year, month)
            )
            shifted = moment.replace(year=year, month=month, day=day)
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "is_first_day_of_quarter",
            "is_last_day_of_quarter",
            "is_leap_day",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 時刻は見ない。四半期は暦の 3 か月で、うるう日は
            # 2 月 29 日（quarter / is_leap_year と同じ流儀）。
            if name == "is_first_day_of_quarter":
                return moment.month % 3 == 1 and moment.day == 1
            if name == "is_last_day_of_quarter":
                return moment.month % 3 == 0 and moment.day == (
                    self._days_in_month(moment.year, moment.month)
                )
            return (moment.month, moment.day) == (2, 29)
        if name == "add_decades":
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            # 📅 年代は 10 年（120 か月）として足し、足した先に
            # その日が無ければ月末へ寄せる（add_years と同じ
            # 流儀。うるう日はうるう年でない年では 2 月末日）。
            shifted = self._shift_months(moment, amount * 120)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 📅 日付だけの入力は日付のまま、日時入力は日時で返す。
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "decades_between":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 日付部分だけを見て、まるごとの月数を 120 で割る
            # （時刻は見ない。まるごとでない年代は 0 の側へ
            # 切り捨てる。years_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            return months // 120 if months >= 0 else -(-months // 120)
        if name in (
            "days_in_fiscal_quarter",
            "days_remaining_in_fiscal_quarter",
            "business_days_in_fiscal_quarter",
            "weekend_days_in_fiscal_quarter",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年度の四半期は 4〜6 月・7〜9 月・10〜12 月・
            # 翌年 1〜3 月（fiscal_quarter と同じ流儀）。
            # 営業日は土日を除く日数、週末は土日の日数
            # （祝日は見ない。時刻は見ない）。残り日数はその日
            # 自身を数えず、終わりの日は 0。
            fiscal = (
                moment.year
                if moment.month >= 4
                else moment.year - 1
            )
            quarter_index = (moment.month - 4) % 12 // 3
            start_index = fiscal * 12 + 3 + quarter_index * 3
            year, month = divmod(start_index, 12)
            month += 1
            if year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(year, month, 1)
            period_days = sum(
                self._days_in_month(
                    (start_index + offset) // 12,
                    (start_index + offset) % 12 + 1,
                )
                for offset in range(3)
            )
            if name == "days_in_fiscal_quarter":
                return period_days
            if name == "days_remaining_in_fiscal_quarter":
                end = first + datetime.timedelta(
                    days=period_days - 1
                )
                return (end - moment.date()).days
            weekend = sum(
                1
                for offset in range(period_days)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name == "weekend_days_in_fiscal_quarter":
                return weekend
            return period_days - weekend
        if name in (
            "weekday_count_in_half_year",
            "weekday_count_in_fiscal_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            weekday = self._require_integer(
                values[1], line, name, "曜日番号"
            )
            if not 1 <= weekday <= 7:
                raise AslRuntimeError(
                    f"line {line}: {name} の曜日番号は月曜が 1、"
                    "日曜が 7 の範囲で書いてください"
                )
            # 📅 半期は 1〜6 月と 7〜12 月、年度は 4 月始まり・
            # 翌年 3 月終わり。最初のその曜日から数える
            # （時刻は見ない）。
            if name == "weekday_count_in_half_year":
                first_month = 1 if moment.month <= 6 else 7
                first = datetime.date(
                    moment.year, first_month, 1
                )
                period_days = sum(
                    self._days_in_month(moment.year, month)
                    for month in range(
                        first_month, first_month + 6
                    )
                )
            else:
                fiscal = (
                    moment.year
                    if moment.month >= 4
                    else moment.year - 1
                )
                if fiscal < 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が日付の範囲を"
                        "超えました"
                    )
                first = datetime.date(fiscal, 4, 1)
                period_days = (
                    366 if self._is_leap_year(fiscal + 1) else 365
                )
            offset = (weekday - first.isoweekday()) % 7
            return (period_days - 1 - offset) // 7 + 1
        if name in (
            "start_of_fiscal_half_year",
            "end_of_fiscal_half_year",
        ):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            # 📅 年度の半期は 4〜9 月と 10〜翌年 3 月。
            # 日付だけの入力は日付のまま、日時入力は時刻を保つ。
            fiscal = (
                moment.year
                if moment.month >= 4
                else moment.year - 1
            )
            half_index = (moment.month - 4) % 12 // 6
            start_index = fiscal * 12 + 3 + half_index * 6
            if name == "end_of_fiscal_half_year":
                start_index += 5
            year, month = divmod(start_index, 12)
            month += 1
            if not 1 <= year <= 9999:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            day = (
                1
                if name == "start_of_fiscal_half_year"
                else self._days_in_month(year, month)
            )
            shifted = moment.replace(year=year, month=month, day=day)
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name in (
            "is_first_day_of_fiscal_year",
            "is_last_day_of_fiscal_year",
            "is_first_day_of_fiscal_half_year",
            "is_last_day_of_fiscal_half_year",
            "fiscal_half_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年度は 4 月始まり・翌年 3 月終わり、年度の半期は
            # 4〜9 月が 1、10〜翌年 3 月が 2（時刻は見ない）。
            if name == "is_first_day_of_fiscal_year":
                return (moment.month, moment.day) == (4, 1)
            if name == "is_last_day_of_fiscal_year":
                return (moment.month, moment.day) == (3, 31)
            if name == "is_first_day_of_fiscal_half_year":
                return moment.month in (4, 10) and moment.day == 1
            if name == "is_last_day_of_fiscal_half_year":
                return (moment.month, moment.day) in (
                    (9, 30),
                    (3, 31),
                )
            return 1 if 4 <= moment.month <= 9 else 2
        if name == "add_centuries":
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            # 📅 世紀は 100 年（1200 か月）として足し、足した先に
            # その日が無ければ月末へ寄せる（add_years と同じ流儀）。
            shifted = self._shift_months(moment, amount * 1200)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "centuries_between":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 まるごとの月数を 1200 で割り、まるごとでない分は
            # 0 の側へ切り捨てる（years_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            return months // 1200 if months >= 0 else -(
                -months // 1200
            )
        if name in (
            "days_in_fiscal_half_year",
            "days_remaining_in_fiscal_half_year",
            "business_days_in_fiscal_half_year",
            "weekend_days_in_fiscal_half_year",
            "weekday_count_in_fiscal_quarter",
            "weekday_count_in_fiscal_half_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            weekday = None
            if name.startswith("weekday_count"):
                weekday = self._require_integer(
                    values[1], line, name, "曜日番号"
                )
                if not 1 <= weekday <= 7:
                    raise AslRuntimeError(
                        f"line {line}: {name} の曜日番号は月曜が 1、"
                        "日曜が 7 の範囲で書いてください"
                    )
            # 📅 年度の四半期は 3 か月、年度の半期は 6 か月で、
            # どちらも 4 月から数える。営業日は土日を除く日数、
            # 週末は土日の日数（祝日と時刻は見ない）。残り日数は
            # その日自身を数えず、終わりの日は 0。
            fiscal = (
                moment.year
                if moment.month >= 4
                else moment.year - 1
            )
            period_months = (
                3
                if name == "weekday_count_in_fiscal_quarter"
                else 6
            )
            period_index = (
                (moment.month - 4) % 12 // period_months
            )
            start_index = (
                fiscal * 12 + 3 + period_index * period_months
            )
            year, month = divmod(start_index, 12)
            month += 1
            if year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(year, month, 1)
            period_days = sum(
                self._days_in_month(
                    (start_index + offset) // 12,
                    (start_index + offset) % 12 + 1,
                )
                for offset in range(period_months)
            )
            if name == "days_in_fiscal_half_year":
                return period_days
            if name == "days_remaining_in_fiscal_half_year":
                elapsed = (moment.date() - first).days
                return period_days - 1 - elapsed
            if weekday is not None:
                offset = (weekday - first.isoweekday()) % 7
                return (period_days - 1 - offset) // 7 + 1
            weekend = sum(
                1
                for offset in range(period_days)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name == "weekend_days_in_fiscal_half_year":
                return weekend
            return period_days - weekend
        if name in (
            "is_first_day_of_half_year",
            "is_last_day_of_half_year",
            "is_first_day_of_week",
            "is_last_day_of_week",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 半期は 1〜6 月と 7〜12 月、週は月曜始まり・
            # 日曜終わり（時刻は見ない）。
            if name == "is_first_day_of_half_year":
                return moment.month in (1, 7) and moment.day == 1
            if name == "is_last_day_of_half_year":
                return (moment.month, moment.day) in (
                    (6, 30),
                    (12, 31),
                )
            if name == "is_first_day_of_week":
                return moment.weekday() == 0
            return moment.weekday() == 6
        if name == "add_millennia":
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            amount = self._require_integer(
                values[1], line, name, "足す数"
            )
            # 📅 千年紀は 1000 年（12000 か月）として足し、足した
            # 先にその日が無ければ月末へ寄せる（add_years と
            # 同じ流儀）。
            shifted = self._shift_months(moment, amount * 12000)
            if shifted is None:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            if has_time:
                return self._format_moment(shifted)
            return shifted.date().isoformat()
        if name == "millennia_between":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 まるごとの月数を 12000 で割り、まるごとでない分は
            # 0 の側へ切り捨てる（years_between と同じ流儀）。
            months = self._complete_months(
                start.date(), end.date()
            )
            return months // 12000 if months >= 0 else -(
                -months // 12000
            )
        if name in (
            "start_of_decade",
            "end_of_decade",
            "days_in_decade",
            "days_remaining_in_decade",
            "business_days_in_decade",
            "weekend_days_in_decade",
            "weekday_count_in_decade",
        ):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            weekday = None
            if name == "weekday_count_in_decade":
                weekday = self._require_integer(
                    values[1], line, name, "曜日番号"
                )
                if not 1 <= weekday <= 7:
                    raise AslRuntimeError(
                        f"line {line}: {name} の曜日番号は月曜が 1、"
                        "日曜が 7 の範囲で書いてください"
                    )
            # 📅 年代は西暦の末尾が 0 の年から 9 の年まで
            # （2026 年なら 2020〜2029 年）。営業日は土日を除く
            # 日数、週末は土日の日数（祝日と時刻は見ない）。
            # 残り日数はその日自身を数えず、終わりの日は 0。
            # 1〜9 年の年代は 0 年から始まるため範囲外とする。
            start_year = moment.year // 10 * 10
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(start_year, 1, 1)
            last = datetime.date(start_year + 9, 12, 31)
            if name in ("start_of_decade", "end_of_decade"):
                target = first if name == "start_of_decade" else last
                shifted = moment.replace(
                    year=target.year,
                    month=target.month,
                    day=target.day,
                )
                if has_time:
                    return self._format_moment(shifted)
                return shifted.date().isoformat()
            period_days = (last - first).days + 1
            if name == "days_in_decade":
                return period_days
            if name == "days_remaining_in_decade":
                return (last - moment.date()).days
            if weekday is not None:
                offset = (weekday - first.isoweekday()) % 7
                return (period_days - 1 - offset) // 7 + 1
            weekend = sum(
                1
                for offset in range(period_days)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name == "weekend_days_in_decade":
                return weekend
            return period_days - weekend
        if name in (
            "is_first_day_of_decade",
            "is_last_day_of_decade",
            "is_first_day_of_century",
            "is_last_day_of_century",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年代は末尾が 0 の年から 9 の年まで、世紀は
            # 末尾が 00 の年から 99 の年まで（2026 年なら
            # 2020〜2029 年と 2000〜2099 年。時刻は見ない）。
            if name == "is_first_day_of_decade":
                return (
                    moment.year % 10 == 0
                    and moment.month == 1
                    and moment.day == 1
                )
            if name == "is_last_day_of_decade":
                return (
                    moment.year % 10 == 9
                    and moment.month == 12
                    and moment.day == 31
                )
            if name == "is_first_day_of_century":
                return (
                    moment.year % 100 == 0
                    and moment.month == 1
                    and moment.day == 1
                )
            return (
                moment.year % 100 == 99
                and moment.month == 12
                and moment.day == 31
            )
        if name in ("is_same_decade", "is_same_century"):
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 年代・世紀の区切りは初めと終わりの判定と
            # 同じ流儀（時刻は見ない）。
            span = 10 if name == "is_same_decade" else 100
            return start.year // span == end.year // span
        if name in (
            "start_of_century",
            "end_of_century",
            "days_in_century",
            "days_remaining_in_century",
            "business_days_in_century",
            "weekend_days_in_century",
            "weekday_count_in_century",
        ):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            weekday = None
            if name == "weekday_count_in_century":
                weekday = self._require_integer(
                    values[1], line, name, "曜日番号"
                )
                if not 1 <= weekday <= 7:
                    raise AslRuntimeError(
                        f"line {line}: {name} の曜日番号は月曜が 1、"
                        "日曜が 7 の範囲で書いてください"
                    )
            # 📅 世紀は西暦の末尾が 00 の年から 99 の年まで
            # （2026 年なら 2000〜2099 年）。営業日は土日を
            # 除く日数、週末は土日の日数（祝日と時刻は
            # 見ない）。残り日数はその日自身を数えず、
            # 終わりの日は 0。1〜99 年の世紀は 0 年から
            # 始まるため範囲外とする。
            start_year = moment.year // 100 * 100
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(start_year, 1, 1)
            last = datetime.date(start_year + 99, 12, 31)
            if name in ("start_of_century", "end_of_century"):
                target = first if name == "start_of_century" else last
                shifted = moment.replace(
                    year=target.year,
                    month=target.month,
                    day=target.day,
                )
                if has_time:
                    return self._format_moment(shifted)
                return shifted.date().isoformat()
            period_days = (last - first).days + 1
            if name == "days_in_century":
                return period_days
            if name == "days_remaining_in_century":
                return (last - moment.date()).days
            if weekday is not None:
                offset = (weekday - first.isoweekday()) % 7
                return (period_days - 1 - offset) // 7 + 1
            # 💡 週末の日数は週の数と余りから数え、世紀の
            # 全日を数え上げない。
            full_weeks, rest = divmod(period_days, 7)
            weekend = full_weeks * 2 + sum(
                1
                for offset in range(rest)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name == "weekend_days_in_century":
                return weekend
            return period_days - weekend
        if name in (
            "is_first_day_of_millennium",
            "is_last_day_of_millennium",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 千年紀は西暦の末尾が 000 の年から 999 の年まで
            # （2026 年なら 2000〜2999 年。時刻は見ない）。
            if name == "is_first_day_of_millennium":
                return (
                    moment.year % 1000 == 0
                    and moment.month == 1
                    and moment.day == 1
                )
            return (
                moment.year % 1000 == 999
                and moment.month == 12
                and moment.day == 31
            )
        if name == "is_same_millennium":
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            # 📅 千年紀の区切りは初めと終わりの判定と同じ
            # 流儀（時刻は見ない）。
            return start.year // 1000 == end.year // 1000
        if name in (
            "decade_start_year",
            "century_start_year",
            "millennium_start_year",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年代・世紀・千年紀の始まる年（2026 年なら
            # 2020 年・2000 年・2000 年。時刻は見ない。
            # 始まりが 0 年になる年は 0 を返す）。
            span = {
                "decade_start_year": 10,
                "century_start_year": 100,
                "millennium_start_year": 1000,
            }[name]
            return moment.year // span * span
        if name in (
            "start_of_millennium",
            "end_of_millennium",
            "days_in_millennium",
            "days_remaining_in_millennium",
            "business_days_in_millennium",
            "weekend_days_in_millennium",
            "weekday_count_in_millennium",
        ):
            moment, has_time = self._parse_moment(
                values[0], line, name
            )
            weekday = None
            if name == "weekday_count_in_millennium":
                weekday = self._require_integer(
                    values[1], line, name, "曜日番号"
                )
                if not 1 <= weekday <= 7:
                    raise AslRuntimeError(
                        f"line {line}: {name} の曜日番号は月曜が 1、"
                        "日曜が 7 の範囲で書いてください"
                    )
            # 📅 千年紀は西暦の末尾が 000 の年から 999 の年まで
            # （2026 年なら 2000〜2999 年）。営業日は土日を
            # 除く日数、週末は土日の日数（祝日と時刻は
            # 見ない）。残り日数はその日自身を数えず、
            # 終わりの日は 0。1〜999 年の千年紀は 0 年から
            # 始まるため範囲外とする。
            start_year = moment.year // 1000 * 1000
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(start_year, 1, 1)
            last = datetime.date(start_year + 999, 12, 31)
            if name in ("start_of_millennium", "end_of_millennium"):
                target = (
                    first if name == "start_of_millennium" else last
                )
                shifted = moment.replace(
                    year=target.year,
                    month=target.month,
                    day=target.day,
                )
                if has_time:
                    return self._format_moment(shifted)
                return shifted.date().isoformat()
            period_days = (last - first).days + 1
            if name == "days_in_millennium":
                return period_days
            if name == "days_remaining_in_millennium":
                return (last - moment.date()).days
            if weekday is not None:
                offset = (weekday - first.isoweekday()) % 7
                return (period_days - 1 - offset) // 7 + 1
            # 💡 週末の日数は週の数と余りから数え、千年紀の
            # 全日を数え上げない。
            full_weeks, rest = divmod(period_days, 7)
            weekend = full_weeks * 2 + sum(
                1
                for offset in range(rest)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name == "weekend_days_in_millennium":
                return weekend
            return period_days - weekend
        if name in (
            "decade_end_year",
            "century_end_year",
            "millennium_end_year",
            "year_in_decade",
            "year_in_century",
            "year_in_millennium",
            "years_elapsed_in_decade",
            "years_elapsed_in_century",
            "years_elapsed_in_millennium",
            "years_remaining_in_decade",
            "years_remaining_in_century",
            "years_remaining_in_millennium",
            "leap_years_in_decade",
            "leap_years_in_century",
            "leap_years_in_millennium",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年代・世紀・千年紀は始まる年の末尾が 0 の区切り
            # （2026 年なら年代は 2020〜2029 年、世紀と千年紀は
            # 2000 年から。時刻は見ない）。何年目かは始まる年を
            # 1 年目とし、過ぎた年数は始まる年では 0、残り年数は
            # 終わる年では 0 とする。始まりが 0 年になる年も
            # decade_start_year と同じ流儀で数えるが、うるう年の
            # 数は期間の日付が表せないため範囲外とする。
            span = 10
            if "century" in name:
                span = 100
            elif "millennium" in name:
                span = 1000
            start_year = moment.year // span * span
            end_year = start_year + span - 1
            if name.endswith("_end_year"):
                return end_year
            if name.startswith("year_in_"):
                return moment.year - start_year + 1
            if name.startswith("years_elapsed_in_"):
                return moment.year - start_year
            if name.startswith("years_remaining_in_"):
                return end_year - moment.year
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            # 💡 うるう年の数は 4 年・100 年・400 年ごとの
            # 割り算から数え、期間の全ての年を数え上げない。
            def leap_years_through(year: int) -> int:
                return year // 4 - year // 100 + year // 400

            return leap_years_through(
                end_year
            ) - leap_years_through(start_year - 1)
        if name in (
            "days_elapsed_in_decade",
            "days_elapsed_in_century",
            "days_elapsed_in_millennium",
            "months_elapsed_in_decade",
            "months_elapsed_in_century",
            "months_elapsed_in_millennium",
            "months_remaining_in_decade",
            "months_remaining_in_century",
            "months_remaining_in_millennium",
            "common_years_in_decade",
            "common_years_in_century",
            "common_years_in_millennium",
            "first_leap_year_in_decade",
            "first_leap_year_in_century",
            "first_leap_year_in_millennium",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年代・世紀・千年紀は始まる年の末尾が 0 の区切り
            # （2026 年なら年代は 2020〜2029 年、世紀と千年紀は
            # 2000 年から。時刻は見ない）。過ぎた日数は初めの日
            # では 0、過ぎた月数は初めの月では 0、残り月数は
            # 終わりの月では 0 とし、どちらもその月自身は数え
            # ない。始まりが 0 年になる年も月数は同じ流儀で
            # 数えるが、日数・平年の数・最初のうるう年は期間の
            # 日付が表せないため範囲外とする。
            span = 10
            if "century" in name:
                span = 100
            elif "millennium" in name:
                span = 1000
            start_year = moment.year // span * span
            end_year = start_year + span - 1
            if name.startswith("months_elapsed_in_"):
                return (moment.year - start_year) * 12 + moment.month - 1
            if name.startswith("months_remaining_in_"):
                return (end_year - moment.year) * 12 + 12 - moment.month
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            if name.startswith("days_elapsed_in_"):
                return (
                    moment.date() - datetime.date(start_year, 1, 1)
                ).days

            # 💡 うるう年かどうかは 4 年・100 年・400 年ごとの
            # 割り切れ方で判定する。平年の数は期間の年数から
            # うるう年の数を引いて求める。
            def is_leap_year(year: int) -> bool:
                return year % 4 == 0 and (
                    year % 100 != 0 or year % 400 == 0
                )

            if name.startswith("first_leap_year_in_"):
                # 💡 最初のうるう年は始まる年から最大でも
                # 8 年以内に現れる（世紀の始まりが平年の
                # 場合）ため、その範囲だけを確かめる。
                for year in range(start_year, end_year + 1):
                    if is_leap_year(year):
                        return year
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )

            def leap_years_through(year: int) -> int:
                return year // 4 - year // 100 + year // 400

            leap_years = leap_years_through(
                end_year
            ) - leap_years_through(start_year - 1)
            return span - leap_years
        if name in (
            "months_in_decade",
            "months_in_century",
            "months_in_millennium",
            "weeks_elapsed_in_decade",
            "weeks_elapsed_in_century",
            "weeks_elapsed_in_millennium",
            "weeks_remaining_in_decade",
            "weeks_remaining_in_century",
            "weeks_remaining_in_millennium",
            "business_days_elapsed_in_decade",
            "business_days_elapsed_in_century",
            "business_days_elapsed_in_millennium",
            "weekend_days_elapsed_in_decade",
            "weekend_days_elapsed_in_century",
            "weekend_days_elapsed_in_millennium",
        ):
            moment, _ = self._parse_moment(values[0], line, name)
            # 📅 年代・世紀・千年紀は始まる年の末尾が 0 の区切り
            # （2026 年なら年代は 2020〜2029 年、世紀と千年紀は
            # 2000 年から。時刻は見ない）。月数は期間全体の月数で、
            # 始まりが 0 年になる年も同じ流儀で数える。過ぎた
            # 週数は過ぎた日数を 7 で割った商、残り週数は残り
            # 日数（その日自身は数えず、終わりの日は 0）を 7 で
            # 割った商とする。過ぎた営業日と週末の日数は、初めの
            # 日からその日の前日までを数え、初めの日ではどちらも
            # 0 とする（営業日は土日を除く日、週末は土日で、
            # 祝日は見ない）。月数以外は始まりが 0 年になる年では
            # 期間の日付が表せないため範囲外とする。
            span = 10
            if "century" in name:
                span = 100
            elif "millennium" in name:
                span = 1000
            if name.startswith("months_in_"):
                return span * 12
            start_year = moment.year // span * span
            if start_year < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が日付の範囲を"
                    "超えました"
                )
            first = datetime.date(start_year, 1, 1)
            elapsed_days = (moment.date() - first).days
            if name.startswith("weeks_elapsed_in_"):
                return elapsed_days // 7
            if name.startswith("weeks_remaining_in_"):
                last = datetime.date(start_year + span - 1, 12, 31)
                return (last - moment.date()).days // 7
            # 💡 週末の日数は週の数と余りから数え、過ぎた
            # 全日を数え上げない。営業日は過ぎた日数から
            # 週末の日数を引いて求める。
            full_weeks, rest = divmod(elapsed_days, 7)
            weekend = full_weeks * 2 + sum(
                1
                for offset in range(rest)
                if (first.weekday() + offset) % 7 >= 5
            )
            if name.startswith("weekend_days_elapsed_in_"):
                return weekend
            return elapsed_days - weekend
        if name in ("days_between", "seconds_between"):
            start, _ = self._parse_moment(values[0], line, name)
            end, _ = self._parse_moment(values[1], line, name)
            difference = end - start
            if name == "days_between":
                # 📅 日付部分だけの差（時刻は見ない）。
                return (end.date() - start.date()).days
            # 📅 秒の差。日付だけの入力はその日の 0 時として数える。
            return difference.days * 86400 + difference.seconds
        # 📅 format_date は見本の文字列で整形する。
        moment, _ = self._parse_moment(values[0], line, name)
        pattern = self._require_string(values[1], line, name)
        return self._format_with_pattern(moment, pattern)

    def _current_moment(self) -> datetime.datetime:
        moment = self._clock()
        if isinstance(moment, datetime.datetime):
            if moment.tzinfo is not None:
                # 📅 時差付きの時刻はローカル時刻に直してから使う。
                moment = moment.astimezone().replace(tzinfo=None)
            return moment.replace(microsecond=0)
        if isinstance(moment, datetime.date):
            return datetime.datetime(
                moment.year, moment.month, moment.day
            )
        raise TypeError("clock は datetime を返してください")

    @staticmethod
    def _format_moment(moment: datetime.datetime) -> str:
        # 📅 %Y の 0 埋めは環境依存のため、年は 4 桁で組み立てる
        # （1000 年未満でも読み戻せる形にする）。
        return (
            f"{moment.year:04d}-{moment.month:02d}-{moment.day:02d} "
            f"{moment.hour:02d}:{moment.minute:02d}:{moment.second:02d}"
        )

    @staticmethod
    def _make_moment(
        parts: list[int], line: int, name: str
    ) -> datetime.datetime:
        padded = parts + [0] * (6 - len(parts))
        try:
            return datetime.datetime(*padded)
        except ValueError:
            raise AslRuntimeError(
                f"line {line}: {name} の日付・時刻は"
                "存在しません（月・日・時・分・秒の範囲を"
                "確認してください）"
            ) from None

    @staticmethod
    def _format_with_pattern(
        moment: datetime.datetime, pattern: str
    ) -> str:
        # 📅 見本の文字列の目印を置き換える。YYYY（年）/ MM（月）/
        # DD（日）/ HH（時）/ mm（分）/ ss（秒）は 0 埋め、W は
        # 曜日の 1 文字（月・火・…）。目印でない文字はそのまま残る。
        replacements = {
            "YYYY": f"{moment.year:04d}",
            "MM": f"{moment.month:02d}",
            "DD": f"{moment.day:02d}",
            "HH": f"{moment.hour:02d}",
            "mm": f"{moment.minute:02d}",
            "ss": f"{moment.second:02d}",
            "W": _WEEKDAY_NAMES[moment.weekday()][0],
        }
        result = pattern
        for token in ("YYYY", "MM", "DD", "HH", "mm", "ss", "W"):
            result = result.replace(token, replacements[token])
        return result

    @staticmethod
    def _is_leap_year(year: int) -> bool:
        # 📅 うるう年は 4 で割り切れ、100 で割り切れる年は
        # 400 でも割り切れるときだけ。
        return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)

    @staticmethod
    def _duration_text(seconds: int) -> str:
        # 📅 秒数を「1日2時間3分4秒」の形にする。0 の単位は
        # 省き、0 秒だけは「0秒」。負の数は先頭に - を付ける。
        if seconds == 0:
            return "0秒"
        sign = "-" if seconds < 0 else ""
        rest = abs(seconds)
        parts = []
        for unit, label in (
            (86400, "日"),
            (3600, "時間"),
            (60, "分"),
            (1, "秒"),
        ):
            amount, rest = divmod(rest, unit)
            if amount:
                parts.append(f"{amount}{label}")
        return sign + "".join(parts)

    @staticmethod
    def _shift_business_days(
        moment: datetime.datetime, amount: int
    ) -> datetime.datetime | None:
        # 📅 土日を飛ばして営業日を足す・引く。着いた日が平日
        # のときだけ数え、0 は週末でもそのまま返す。日付の
        # 範囲（1 年から 9999 年）を超えたら None。
        if amount == 0:
            return moment
        step = 1 if amount > 0 else -1
        remaining = abs(amount)
        current = moment
        try:
            # 📅 7 日進む間に平日は必ず 5 日あるので、残りが
            # 5 より多い間は週単位で跳ばす（最後の 5 日以内は
            # 1 日ずつ数えて、週末に着かないようにする）。
            while remaining > 5:
                current += datetime.timedelta(days=7 * step)
                remaining -= 5
            while remaining:
                current += datetime.timedelta(days=step)
                if current.weekday() < 5:
                    remaining -= 1
        except OverflowError:
            return None
        return current
