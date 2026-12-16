#pragma once
#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vector>

namespace decor_calls {
inline bool equal(Ja2InputClip a,Ja2InputClip b) {
    return a.left==b.left && a.top==b.top && a.right==b.right && a.bottom==b.bottom;
}

inline bool overlay(Ja2InputArea a,Ja2InputClip clip,uint16_t width,uint16_t height,
        uint32_t flags,int8_t style,uint8_t text,uint8_t gray,Ja2ButtonOverlay got) {
    if (style==1) {
        const bool checkbox=(flags&4096) && !(flags&32);
        style=checkbox || !text ? 2 : 3;
    }
    const Ja2InputClip rect{std::max({int(a.left),clip.left,0}),std::max({int(a.top),clip.top,0}),
        std::min({int(a.right),clip.right,int(width)}),std::min({int(a.bottom),clip.bottom,int(height)})};
    if ((flags&1) || gray || (style!=2 && style!=3) || rect.left>=rect.right || rect.top>=rect.bottom)
        return got.style==0 && equal(got.rect,{});
    return got.style==static_cast<uint32_t>(style) && equal(got.rect,rect);
}

class Before {
    const uint8_t* data;
    std::size_t pitch,rowSize=0;
    std::vector<uint8_t> expected;
public:
    Before(const uint8_t* pixels,std::size_t bytes,uint32_t stride,uint32_t width,uint32_t height,
           Ja2InputClip r,uint32_t style,uint16_t fill,const uint16_t* shade,std::size_t entries) noexcept
        : data(pixels),pitch(stride) {
        if (!pixels || !width || width>65535 || !height || height>65535 || pitch<width*2 ||
            bytes/pitch<height || r.left<0 || r.top<0 || r.right<=r.left || r.bottom<=r.top ||
            r.right>int(width) || r.bottom>int(height) || (style && style!=2 && style!=3) ||
            (style==3 && (!shade || entries!=65536))) return;
        const int x0=std::max(0,r.left-1),y0=std::max(0,r.top-1);
        const int x1=std::min(int(width),r.right+1),y1=std::min(int(height),r.bottom+1);
        data+=y0*pitch+x0*2;
        rowSize=std::size_t(x1-x0)*2;
        try { expected.resize(rowSize*(y1-y0)); }
        catch (...) { return; }
        for (int y=y0;y<y1;++y) {
            auto* row=expected.data()+rowSize*(y-y0);
            std::memcpy(row,data+pitch*(y-y0),rowSize);
            if (y<r.top || y>=r.bottom) continue;
            for (int x=r.left;x<r.right;++x) {
                auto* at=row+2*(x-x0);
                uint16_t color=fill;
                if (style==3) {
                    std::memcpy(&color,at,2);
                    color=shade[color];
                } else if (style==2) {
                    if (x!=r.left && ((x-r.left+y-r.top)&1)) continue;
                    color=0;
                }
                std::memcpy(at,&color,2);
            }
        }
    }
    bool matches(uint32_t status) const noexcept {
        if (status!=1 || expected.empty()) return false;
        for (std::size_t y=0;y<expected.size()/rowSize;++y)
            if (std::memcmp(data+y*pitch,expected.data()+y*rowSize,rowSize)) return false;
        return true;
    }
};

class Trace {
    Ja2InputArea button;
    Ja2InputClip clip,fill,area;
    Ja2ButtonTile tile;
    void* target;
    Ja2ButtonVisitor visit;
    int firstX=0,firstY=0,pairs=0,high=0;
    std::size_t fills=0,columns=0,tiles=0,total=0,seen=0;
    bool ok=true;

    static int start(int origin,int offset,int size,int limit) {
        int relative=offset%size;
        if (relative>=0) relative-=size;
        const int first=origin+relative;
        return first+std::max(0,(limit-first)/size-1)*size;
    }

    bool check(Ja2ButtonPiece p,std::size_t i) const {
        if (i>=total) return false;
        if (i<fills) return !p.part && !p.x && !p.y && !p.index && equal(p.rect,fill);
        i-=fills;
        if (i<tiles)
            return p.part==1 && p.index==tile.frame && equal(p.rect,area) &&
                p.x==firstX+int(i%columns)*tile.step_x && p.y==firstY+int(i/columns)*tile.step_y;
        i-=tiles;
        if (p.part!=2 || !equal(p.rect,clip)) return false;
        const auto q=int(i/2);
        const bool second=(i&1)!=0;
        if (q<=pairs) {
            const int index=q==pairs?2:int(q!=0);
            return p.index==index+(second?5:0) && p.x==(q==pairs?button.right-3:button.x+q*3) &&
                   p.y==(second?button.bottom-2:button.y);
        }
        const int side=q-pairs-1;
        const bool odd=(button.bottom-button.y)%2!=0;
        const int dy=odd && !side ? (high-1)*2-1 : (side+int(!odd))*2;
        return p.index==(second?4:3) && p.x==(second?button.right-3:button.x) && p.y==button.y+dy;
    }
public:
    Trace(Ja2InputArea b,Ja2InputClip c,uint32_t flags,Ja2ButtonTile t,void* context,Ja2ButtonVisitor fn)
        : button(b),clip(c),fill{std::max(c.left,int(b.x)),std::max(c.top,int(b.y)),
          std::min(c.right,int(b.right)),std::min(c.bottom,int(b.bottom))},
          area(fill),tile(t),target(context),visit(fn) {
        if (!fn || c.left<0 || c.top<0 || c.left>c.right || c.right>65535 || c.top>c.bottom || c.bottom>65535 ||
            (t.enabled && (t.step_x<1 || t.step_y<1 || t.step_x>98302 || t.step_y>98302))) {
            ok=false;
            return;
        }
        fills=fill.left<fill.right && fill.top<fill.bottom;
        if (t.enabled) {
            const int shift=(flags&2)!=0;
            area.left=std::max(area.left,b.x+shift);
            area.top=std::max(area.top,b.y+shift);
            if (area.left<area.right && area.top<area.bottom) {
                firstX=start(b.x+shift,t.dx,t.step_x,area.left);
                firstY=start(b.y+shift,t.dy,t.step_y,area.top);
                columns=(area.right-firstX+t.step_x-1)/t.step_x;
                tiles=columns*((area.bottom-firstY+t.step_y-1)/t.step_y);
            }
        }
        pairs=std::max(0,(b.right-b.x)/3);
        high=(b.bottom-b.y)/2;
        total=fills+tiles+2*(pairs+1+int((b.bottom-b.y)%2!=0)+std::max(0,high-2));
    }

    static uint8_t call(void* p,Ja2ButtonPiece piece) noexcept {
        auto& self=*static_cast<Trace*>(p);
        if (!self.check(piece,self.seen++)) self.ok=false;
        if (!self.visit) return 0;
        const auto result=self.visit(self.target,piece);
        if (!result) self.ok=false;
        return result;
    }
    bool matches(uint32_t status) const { return ok && seen==total && status==1; }
};
}
