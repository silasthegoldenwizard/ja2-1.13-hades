// Exercise the real p710_images object and the generated C ABI. Only this
// executable interposes calls or injects failures.
#include "STCI.h"
#include "himage.h"
#include "fixtures.h"
#include "ja2_stci.h"
#include <zlib.h>
#include <array>
#include <cstring>
#include <iostream>
#include <stdexcept>

namespace {
unsigned headers, frames, inflates;
bool rejectHeader, rejectFrame;
#ifdef P710_TEST_RUST_STCI_DEFLATE
unsigned deflates, starts, ends;
bool rejectDeflate;
#endif

void check(bool value, const char *label) {
    if (!value) throw std::runtime_error(label);
}

void run(image_type &image) {
    std::strcpy(image.ImageFile, "sprite.sti");
    check(IsSTCIETRLEFile(image.ImageFile) && headers == 1 && !frames, "header-only query");
    check(LoadSTCIFileToImage(&image, IMAGE_ALLDATA) && headers == 2 && frames == 2,
          "full sprite load");
    check(image.usNumberOfObjects == 2 && !inflates, "ETRLE without zlib");

    std::array<unsigned char, sizeof(image)> before{};
    std::memcpy(before.data(), &image, before.size());
    rejectHeader = true;
    check(!IsSTCIETRLEFile(image.ImageFile), "query respects rejected header");
    check(!LoadSTCIFileToImage(&image, IMAGE_ALLDATA) && headers == 4 && frames == 2,
          "no retry after rejected header");
    check(!std::memcmp(&image, before.data(), before.size()), "old image after header failure");
    rejectHeader = false;
    rejectFrame = true;
    check(!LoadSTCIFileToImage(&image, IMAGE_PALETTE) && headers == 5 && frames == 3,
          "palette-only request still checks ETRLE");
    check(!std::memcmp(&image, before.data(), before.size()), "old image after frame failure");
    rejectFrame = false;
    ReleaseImageData(&image, IMAGE_ALLDATA);

    std::strcpy(image.ImageFile, "rgb16_zlib.sti");
    check(LoadSTCIFileToImage(&image, IMAGE_ALLDATA) && (image.fFlags & IMAGE_COMPRESSED),
          "compressed representation retained");
#ifdef P710_TEST_RUST_STCI_DEFLATE
    check(deflates == 1 && starts == 0 && inflates == 0 && ends == 0 && frames == 3,
          "pure Rust zlib validation without ETRLE");
    ReleaseImageData(&image, IMAGE_ALLDATA);
    std::strcpy(image.ImageFile, "indexed8_zlib.sti");
    check(LoadSTCIFileToImage(&image, IMAGE_PALETTE) && image.pPalette && !image.pImageData,
          "palette-only request still validates compressed stream");
    check(deflates == 2 && starts == 0 && inflates == 0 && ends == 0,
          "palette-only pure Rust zlib call");
#else
    check(inflates && frames == 3, "C++ zlib validation without ETRLE");
#endif
    ReleaseImageData(&image, IMAGE_ALLDATA);
    for (const char *name : {"bad_deflate_checksum.sti", "bad_deflate_truncated.sti",
                             "bad_deflate_header.sti", "bad_deflate_size.sti"}) {
        std::strcpy(image.ImageFile, name);
#ifdef P710_TEST_RUST_STCI_DEFLATE
        const unsigned calls = deflates;
#else
        const unsigned calls = inflates;
#endif
        check(!LoadSTCIFileToImage(&image, IMAGE_ALLDATA), name);
        const bool invalidSize = !std::strcmp(name, "bad_deflate_size.sti");
#ifdef P710_TEST_RUST_STCI_DEFLATE
        check((deflates == calls) == invalidSize, "reject size before Rust, streams in Rust");
#else
        check((inflates == calls) == invalidSize, "reject size before inflate, streams during inflate");
#endif
    }
#ifdef P710_TEST_RUST_STCI_DEFLATE
    check(deflates == 5 && starts == 0 && inflates == 0 && ends == 0,
          "valid and malformed streams avoid libz");
    std::strcpy(image.ImageFile, "rgb16_zlib.sti");
    rejectDeflate = true;
    check(!LoadSTCIFileToImage(&image, IMAGE_ALLDATA) && !image.pImageData,
          "Rust stream rejection has no C++ retry or partial image");
    rejectDeflate = false;
    check(headers == 12 && frames == 3 && deflates == 6,
          "all files used the expected Rust functions");
#else
    check(headers == 10 && frames == 3, "all files used the expected Rust functions");
#endif
}
}

extern "C" decltype(ja2_stci_decode_header) __real_ja2_stci_decode_header;
extern "C" uint32_t __wrap_ja2_stci_decode_header(const uint8_t *p, size_t n, size_t size,
                                                  Ja2StciHeader *out) {
    ++headers;
    if (rejectHeader) return JA2_STCI_INVALID;
    return __real_ja2_stci_decode_header(p, n, size, out);
}

extern "C" decltype(ja2_stci_decode_subimage) __real_ja2_stci_decode_subimage;
extern "C" uint32_t __wrap_ja2_stci_decode_subimage(const uint8_t *p, size_t n,
    const uint8_t *pixels, size_t size, Ja2StciSubimage *out) {
    ++frames;
    if (rejectFrame) return JA2_STCI_SPAN;
    return __real_ja2_stci_decode_subimage(p, n, pixels, size, out);
}

#ifdef P710_TEST_RUST_STCI_DEFLATE
extern "C" decltype(ja2_stci_validate_deflate) __real_ja2_stci_validate_deflate;
extern "C" uint32_t __wrap_ja2_stci_validate_deflate(
    const uint8_t *p, size_t stored, uint32_t original) {
    ++deflates;
    if (rejectDeflate) return JA2_STCI_INVALID;
    return __real_ja2_stci_validate_deflate(p, stored, original);
}

extern "C" decltype(inflateInit_) __real_inflateInit_;
extern "C" int __wrap_inflateInit_(z_streamp stream, const char *version, int size) {
    ++starts;
    return __real_inflateInit_(stream, version, size);
}
#endif

extern "C" decltype(inflate) __real_inflate;
extern "C" int __wrap_inflate(z_streamp stream, int flush) {
    ++inflates;
    return __real_inflate(stream, flush);
}

#ifdef P710_TEST_RUST_STCI_DEFLATE
extern "C" decltype(inflateEnd) __real_inflateEnd;
extern "C" int __wrap_inflateEnd(z_streamp stream) {
    ++ends;
    return __real_inflateEnd(stream);
}
#endif

int main(int argc, char **argv) {
    if (argc != 2 || !mountInputs(vfs::Path(argv[1]))) return 1;
    ConfigureRGB565ImageFormat();
    image_type image{};
    int status = 0;
    try {
        run(image);
#ifdef P710_TEST_RUST_STCI_DEFLATE
        std::cout << headers << " header, " << frames << " subimage, " << deflates
                  << " Rust deflate, " << inflates << " inflate calls\n";
#else
        std::cout << headers << " header, " << frames << " subimage, " << inflates
                  << " inflate calls\n";
#endif
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        status = 1;
    }
    ReleaseImageData(&image, IMAGE_ALLDATA);
    closeInputs();
    return status;
}
