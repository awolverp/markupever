from pathlib import Path

import pytest

from markupever import BaseNode, HtmlOptions, TreeDom, parse

from .html5lib_format import (
    TreeTestCase,
    format_dom_as_html5lib,
    parse_dat_file,
    parse_fragment_context,
)

_FIXTURES_DIR = Path(__file__).resolve().parent.parent / "fixtures" / "html5lib" / "tree-construction"


# Known upstream html5ever 0.40.1 vs WPT HEAD divergences (all strict xfail so fixes surface immediately).
EXPECTED_FAILURES: dict[tuple[str, bool], str] = {
    (
        "processing-instructions.dat#0",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#0",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#1",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#1",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#2",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#2",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#3",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#3",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#4",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#4",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#5",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#5",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#6",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#6",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#7",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#7",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#8",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#8",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#9",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#9",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#10",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#10",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#11",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#11",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#12",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#12",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#13",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#13",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#14",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#14",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#15",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#15",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#16",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#16",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#17",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#17",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#18",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#18",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#19",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#19",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#20",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#20",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#21",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#21",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#22",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#22",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#23",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#23",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#24",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#24",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#25",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#25",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#26",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#26",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#27",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#27",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#28",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#28",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#29",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#29",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#30",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#30",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#31",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#31",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#32",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#32",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#33",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#33",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#34",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#34",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#35",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#35",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#36",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#36",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#37",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#37",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#38",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#38",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#39",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#39",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#40",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#40",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#41",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#41",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#42",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#42",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#43",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#43",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#44",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#44",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#45",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#45",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#46",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#46",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#47",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#47",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#48",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#48",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#49",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#49",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#50",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#50",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#51",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#51",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#52",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#52",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#53",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#53",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#54",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#54",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#55",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#55",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#56",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#56",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#57",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#57",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#58",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#58",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#59",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#59",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#60",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#60",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#61",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#61",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#62",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#62",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#63",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#63",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#64",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#64",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#100",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#100",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#101",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#101",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#102",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#102",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#103",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#103",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#104",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#104",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#105",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#105",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#107",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#107",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#108",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#108",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#109",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#109",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#110",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#110",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#113",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#113",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#114",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#114",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#115",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#115",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#116",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#116",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#117",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#117",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#118",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#118",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#119",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#119",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#123",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#123",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "processing-instructions.dat#122",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#39",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#39",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#43",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#43",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#46",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "tests1.dat#46",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "html5test-com.dat#11",
        True,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    (
        "html5test-com.dat#11",
        False,
    ): "html5ever 0.40.1 treats <?...> in HTML as bogus comments instead of the newer WPT HTML5 PI spec",
    ("search-element.dat#3", True): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#3", False): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#4", True): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#4", False): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#5", True): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#5", False): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#6", True): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#6", False): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#7", True): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("search-element.dat#7", False): "html5ever 0.40.1 predates the updated WPT <search> element rules",
    ("template.dat#43", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#43", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#44", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#44", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#45", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#45", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#116", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#116", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#119", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#119", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#123", True): "html5ever 0.40.1 template/frameset/form edge case",
    ("template.dat#123", False): "html5ever 0.40.1 template/frameset/form edge case",
    ("webkit02.dat#44", True): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#44", False): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#45", True): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#45", False): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#46", True): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#46", False): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#47", True): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("webkit02.dat#47", False): "html5ever 0.40.1 <selectedcontent> auto-closed by </button> does not clone option",
    ("tests_innerHTML_1.dat#75", True): "html5ever 0.40.1 <input><option> in select fragment context",
    ("tests_innerHTML_1.dat#75", False): "html5ever 0.40.1 <input><option> in select fragment context",
}


def _reachable_count(dom: TreeDom) -> int:
    count = 0
    pending: list[BaseNode] = [dom.root]
    while pending:
        node = pending.pop()
        count += 1
        pending.extend(node.children())

    return count


def _collect_cases() -> list[tuple[TreeTestCase, bool]]:
    if not _FIXTURES_DIR.is_dir():
        return []

    params: list[tuple[TreeTestCase, bool]] = []
    for path in sorted(_FIXTURES_DIR.rglob("*.dat")):
        # scripted_*.dat require executing embedded JS (document.write / DOM mutations).
        if path.name.startswith("scripted_"):
            continue

        for case in parse_dat_file(path):
            modes = (True, False) if case.scripting is None else (case.scripting,)
            for scripting in modes:
                params.append((case, scripting))

    return params


_CASES = _collect_cases()


def _make_pytest_params():
    result = []
    for case, scripting in _CASES:
        mode = "script-on" if scripting else "script-off"
        marks = []
        reason = EXPECTED_FAILURES.get((case.test_id, scripting))
        if reason is not None:
            marks.append(pytest.mark.xfail(reason=reason, strict=True))

        result.append(pytest.param(case, scripting, id=f"{case.test_id}[{mode}]", marks=marks))

    return result


@pytest.mark.skipif(not _CASES, reason="html5lib/WPT tree-construction fixtures not present")
@pytest.mark.parametrize(("case", "scripting"), _make_pytest_params())
def test_wpt_html5_treebuilder(case: TreeTestCase, scripting: bool) -> None:
    if case.fragment_context is not None:
        opts = HtmlOptions(
            fragment_context=parse_fragment_context(case.fragment_context),
            scripting_enabled=scripting,
        )
    else:
        opts = HtmlOptions(full_document=True, scripting_enabled=scripting)

    dom = parse(case.data, opts)
    assert format_dom_as_html5lib(dom) == case.expected
    assert dom.live_count() == _reachable_count(dom)
