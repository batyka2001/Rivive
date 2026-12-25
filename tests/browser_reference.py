"""Run the supplied DDNet browser algorithms on deterministic inputs."""
import argparse
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parents[1] / "ddnet/src/engine"
SOURCE = (ENGINE / "client/serverbrowser.cpp").read_text()
HEADER = (ENGINE / "serverbrowser.h").read_text()
FIXTURE = HERE / "fixtures/ddnet_browser_81a2cb137.txt"


def extract(pattern, text=SOURCE):
    result = re.search(pattern, text, re.MULTILINE | re.DOTALL)
    if result is None:
        raise ValueError(f"Cannot locate DDNet source for {pattern}")
    return result[0]


def method(name):
    return extract(r"^(?:bool|void|int) " + re.escape(name) + r"\([^\n]*\)(?: const)?\n\{.*?^\}")


# Reproduce only the data fields accessed by the original method bodies.
STUBS = """
#include <algorithm>
#include <cstring>
#include <iostream>
#include <iterator>
#include <numeric>
#include <vector>
int str_length(const char *s) { return std::strlen(s); }
int str_comp(const char *a,const char *b) { return std::strcmp(a,b); }
bool str_startswith(const char *s,const char *p) { return !std::strncmp(s,p,std::strlen(p)); }
enum class TRISTATE { NONE, SOME, ALL };
struct CServerInfo {
    enum { LOC_UNKNOWN, LOC_AFRICA, LOC_ASIA, LOC_AUSTRALIA, LOC_EUROPE,
           LOC_NORTH_AMERICA, LOC_SOUTH_AMERICA, LOC_CHINA, NUM_LOCS };
    static int EstimateLatency(int,int);
    static bool ParseLocation(int*,const char*);
    const char *m_aName, *m_aMap, *m_aGameType;
    int m_NumFilteredPlayers, m_Latency, m_FriendNum;
    TRISTATE m_Favorite;
    int m_NumPlayers, m_NumClients;
    struct Client { bool m_Player; const char *m_aName, *m_aClan; };
    std::vector<Client> m_vClients;
};
struct CServerEntry { CServerInfo m_Info; bool m_GotInfo = true; };
struct { int m_BrFilterSpectators, m_BrFilterConnectingPlayers, m_BrSort, m_BrSortOrder; } g_Config;
"""

MAIN = r"""
int main() {
    CServerBrowser b;
    CServerEntry rows[] = {
        {{"Zulu","X","DDRace",0,0,0,TRISTATE::NONE}},
        {{"Beta","Z","DM",3,25,2,TRISTATE::ALL}},
        {{"Alpha","Y","DM",5,99,0,TRISTATE::NONE}},
        {{"Kilo","Z","CTF",9,100,2,TRISTATE::ALL}},
        {{"Beta","Y","Race",3,101,1,TRISTATE::NONE}},
        {{"Echo","X","CTF",3,199,0,TRISTATE::ALL}},
        {{"Oscar","X","Race",12,200,1,TRISTATE::NONE}},
        {{"Echo","Y","DM",0,999,0,TRISTATE::ALL}},
        {{"Beta","Z","DM",3,25,2,TRISTATE::ALL}},
    };
    for (auto &row : rows) {
        const auto &s = row.m_Info;
        std::cout << "D " << s.m_aName << " " << s.m_aMap << " " << s.m_aGameType
            << " " << s.m_NumFilteredPlayers << " " << s.m_Latency << " "
            << s.m_FriendNum << " " << (s.m_Favorite != TRISTATE::NONE) << "\n";
        b.m_vpServerlist.push_back(&row);
    }
    for(int key=0; key<=IServerBrowser::SORT_FAVORITES; ++key) {
        for(int order=0; order<3; ++order) {
            g_Config.m_BrSort = key;
            g_Config.m_BrSortOrder = order;
            b.m_vSortedServerlist.resize(std::size(rows));
            std::iota(b.m_vSortedServerlist.begin(), b.m_vSortedServerlist.end(), 0);
            b.SortReference();
            std::cout << "S " << key << " " << order;
            for(int i : b.m_vSortedServerlist) std::cout << " " << i;
            std::cout << "\n";
        }
    }
    const char *regions[] = {"af","as:cn","as:jp","eu:de","na","oc","sa","an","unknown","eu","as:cn:hk"};
    for(auto a : regions) for(auto c : regions) {
        int x,y;
        CServerInfo::ParseLocation(&x,a);
        CServerInfo::ParseLocation(&y,c);
        std::cout << "E " << a << " " << c << " " << CServerInfo::EstimateLatency(x,y) << "\n";
    }
    CServerInfo s{};
    s.m_vClients = {{true,"Runner",""},{true,"(connecting)",""},{false,"(connecting)",""},
        {false,"(connecting)","Other"},{false,"Watcher",""}};
    s.m_NumPlayers = 2;
    s.m_NumClients = 5;
    for(int spec=0; spec<=1; ++spec) for(int conn=0; conn<=1; ++conn) {
        g_Config.m_BrFilterSpectators = spec;
        g_Config.m_BrFilterConnectingPlayers = conn;
        b.UpdateServerFilteredPlayers(&s);
        std::cout << "F " << spec << " " << conn << " " << s.m_NumFilteredPlayers << "\n";
    }
}
"""


def generate():
    keys = extract(r"enum\s*\{\s*SORT_NAME = 0,.*?SORT_FAVORITES,\s*\};", HEADER)
    funcs = re.findall(r"^bool CServerBrowser::(SortCompare\w+)\(", SOURCE, re.MULTILINE)
    harness = STUBS + "struct IServerBrowser {" + keys + "};\n"
    harness += """struct CServerBrowser {
        std::vector<CServerEntry*> m_vpServerlist;
        std::vector<int> m_vSortedServerlist;
        void UpdateServerFilteredPlayers(CServerInfo*) const;
        void SortReference();
    """
    harness += "".join(f"bool {f}(int,int) const;\n" for f in funcs) + "};\n"
    harness += extract(r"^class CSortWrap\n\{.*?^\};")
    for name in ["CServerInfo::EstimateLatency", "CServerInfo::ParseLocation",
                 "CServerBrowser::UpdateServerFilteredPlayers",
                 *("CServerBrowser::" + f for f in funcs)]:
        harness += "\n" + method(name)
    sort = extract(r"^\s*if\(g_Config.m_BrSortOrder == 2 .*?(?=\n\s*m_Sorthash = SortHash\(\);)")
    harness += "\nvoid CServerBrowser::SortReference() {" + sort + "\n}\n" + MAIN
    with tempfile.TemporaryDirectory() as tmp:
        cpp, exe = Path(tmp) / "browser.cpp", Path(tmp) / "browser"
        cpp.write_text(harness)
        subprocess.run(["g++", "-std=c++17", "-O2", cpp, "-o", exe], check=True)
        return subprocess.check_output([exe], text=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    expected = generate()
    if parser.parse_args().check:
        if expected != FIXTURE.read_text():
            raise SystemExit(f"Reference changed: {FIXTURE}")
    else:
        FIXTURE.write_text(expected)
    print(f"DDNet browser reference: {len(expected.splitlines())} rows")
