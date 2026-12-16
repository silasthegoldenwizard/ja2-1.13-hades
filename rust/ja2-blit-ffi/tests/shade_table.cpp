#include "vobject_types.h"
#include "FileManIO.h"
#include "Shade Table Util.h"

#include <array>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <stdexcept>

namespace {
enum class ReadMode { Full, Short, Failure, Exception };
ReadMode mode=ReadMode::Full;
bool exists=true;
HWFILE opened=1;
unsigned reads=0,closes=0,checks=0;

void check(bool condition,const char* message)
{
    ++checks;
    if(!condition) throw std::runtime_error(message);
}

void reset(ReadMode next,bool fileExists=true,HWFILE handle=1)
{
    mode=next;exists=fileExists;opened=handle;reads=0;closes=0;
}

void empty(const SGPVObject& object)
{
    for(auto* shade:object.pShades) check(!shade,"failed load releases every shade table");
}

void release(SGPVObject& object)
{
    for(auto*& shade:object.pShades) {
        std::free(shade);
        shade=nullptr;
    }
}
}

extern "C" BOOLEAN __wrap__Z10FileExistsPKc(const char*) { return exists; }
extern "C" HWFILE __wrap__Z8FileOpenPcjhS_(CHAR8*,UINT32,BOOLEAN,CHAR8*) { return opened; }
extern "C" void __wrap__Z9FileClosej(HWFILE) { ++closes; }
extern "C" BOOLEAN __wrap__Z8FileReadjPvjPj(HWFILE,void* destination,UINT32 bytes,
                                              UINT32* bytesRead)
{
    const unsigned call=reads++;
    std::memset(destination,static_cast<int>(call+1),bytes);
    if(mode==ReadMode::Exception && call==5) throw std::runtime_error("synthetic read failure");
    if(mode==ReadMode::Failure && call==5) {
        *bytesRead=0;
        return FALSE;
    }
    *bytesRead=(mode==ReadMode::Short && call==5) ? bytes-1 : bytes;
    return TRUE;
}

int main()
{
    try {
        std::strcpy(TileSurfaceFilenames[0],"tiles.sti");
        SGPVObject object{};

        reset(ReadMode::Full,false);
        check(!LoadShadeTable(&object,0)&&reads==0&&closes==0,"missing table falls back");
        empty(object);

        reset(ReadMode::Full,true,0);
        check(!LoadShadeTable(&object,0)&&reads==0&&closes==0,"failed open falls back");
        empty(object);

        for(const auto failure:{ReadMode::Short,ReadMode::Failure,ReadMode::Exception}) {
            reset(failure);
            check(!LoadShadeTable(&object,0)&&reads==6&&closes==1,"incomplete table falls back");
            empty(object);
        }

        reset(ReadMode::Full);
        check(LoadShadeTable(&object,0)&&reads==16&&closes==1,"complete table loads");
        for(unsigned table=0;table<16;++table) {
            check(object.pShades[table],"complete table owns every palette");
            const auto expected=static_cast<UINT8>(table+1);
            const auto* bytes=reinterpret_cast<const UINT8*>(object.pShades[table]);
            check(bytes[0]==expected&&bytes[511]==expected,"complete palette bytes are initialized");
        }
        release(object);
        std::cout<<checks<<" shade-table input checks passed\n";
        return 0;
    } catch(const std::exception& error) {
        std::cerr<<error.what()<<'\n';
        return 1;
    }
}
