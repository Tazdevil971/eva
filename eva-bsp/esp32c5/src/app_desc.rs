#[repr(C)]
struct AppDesc {
    magic: u32,
    secure_version: u32,
    reserved1: [u32; 2],
    version: [u8; 32],
    project_name: [u8; 32],
    time: [u8; 16],
    date: [u8; 16],
    idf_ver: [u8; 32],
    elf_sha256: [u8; 32],
    min_efuse_blk_rev: u16,
    max_efuse_blk_rev: u16,
    mmu_page_size: u8,
    reserved3: [u8; 2],
    reserved2: [u32; 18],
}

const _: () = assert!(size_of::<AppDesc>() == 256);

#[used]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".flash.appdesc")]
static esp_app_desc: AppDesc = AppDesc {
    magic: 0xABCD_5432,
    secure_version: 0,
    reserved1: [0; 2],
    version: [0; 32],
    project_name: [0; 32],
    time: [0; 16],
    date: [0; 16],
    idf_ver: [0; 32],
    elf_sha256: [0; 32],
    min_efuse_blk_rev: 0,
    max_efuse_blk_rev: u16::MAX,
    mmu_page_size: 16, // log2(64 KiB)
    reserved3: [0; 2],
    reserved2: [0; 18],
};