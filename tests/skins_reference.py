"""Build deterministic skin conversion vectors using the supplied CTeeInfo."""
import argparse
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
DDNET = HERE.parents[1] / "ddnet"
SERVER = DDNET / "src/game/server"
FIXTURE = HERE / "fixtures/ddnet_skins_81a2cb137.txt"

# CTeeInfo uses generated protocol headers only for the part indices and
# name bounds. The two string helpers see ASCII inputs shorter than 24 bytes.
PRELUDE = """
#include <base/color.h>
#include <cstring>
#include <iostream>
constexpr int MAX_SKIN_LENGTH = 24;
int str_comp(const char *a, const char *b) {return std::strcmp(a,b);}
template<size_t N> void str_copy(char (&out)[N], const char *s) {
    if (std::strlen(s)>=N) std::abort();
    std::strcpy(out,s);
}
"""

DRIVER = r"""
int main() {
    for (const auto &skin : STANDARD_SKINS) {
        for (int custom : {0, 1}) {
            CTeeInfo t(skin.m_aSkinName,custom,0x123456,0x654321);
            t.ToSixup();
            std::cout << skin.m_aSkinName << '|' << custom;
            for (auto &part : t.m_aaSkinPartNames) std::cout << '|' << part;
            for (bool use : t.m_aUseCustomColors) std::cout << '|' << use;
            for (int color : t.m_aSkinPartColors) std::cout << '|' << color;
            t.FromSixup();
            std::cout << '|' << t.m_aSkinName << '|' << t.m_UseCustomColor
                      << '|' << t.m_ColorBody << '|' << t.m_ColorFeet << '\n';
        }
    }
    for (int i=0;i<256;i++) {
        CTeeInfo t("default",1,i,0);
        t.ToSixup();
        t.m_aSkinPartColors[protocol7::SKINPART_FEET] = i;
        std::cout << i << '|' << t.m_aSkinPartColors[protocol7::SKINPART_BODY];
        t.FromSixup();
        std::cout << '|' << t.m_ColorFeet << '\n';
    }
}
"""


def reference():
    seven = (DDNET / "datasrc/seven/network.py").read_text()
    enum = seven[seven.index("SKINPART_BODY ="):].split("}", 1)[0]
    constants = "namespace protocol7 { using ::MAX_SKIN_LENGTH; enum {" + enum + "}; }\n"
    header = (SERVER / "teeinfo.h").read_text()
    header = header[header.index("class CTeeInfo"):header.rindex("#endif")]
    source = (SERVER / "teeinfo.cpp").read_text()
    source = source[source.index("class CStandardSkin"):]
    with tempfile.TemporaryDirectory() as directory:
        binary = Path(directory) / "reference"
        subprocess.run(["c++", "-std=c++20", "-I", DDNET / "src", "-x", "c++",
                        "-", "-o", binary], check=True, text=True,
                       input=PRELUDE + constants + header + source + DRIVER)
        return subprocess.check_output([binary], text=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    data = reference()
    if parser.parse_args().check:
        if FIXTURE.read_text() != data:
            raise SystemExit("DDNet skin reference changed")
    else:
        FIXTURE.write_text(data)
    print("DDNet skin reference", len(data.splitlines()), "rows")
