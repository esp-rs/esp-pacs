#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - L1 instruction Cache(L1-ICache) control register"]
    #[inline(always)]
    pub const fn l1_icache_ctrl(self) -> L1_ICACHE_CTRL {
        unsafe { <L1_ICACHE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - L1 data Cache(L1-DCache) control register"]
    #[inline(always)]
    pub const fn l1_dcache_ctrl(self) -> L1_DCACHE_CTRL {
        unsafe { <L1_DCACHE_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Bypass Cache configure register"]
    #[inline(always)]
    pub const fn l1_bypass_cache_conf(self) -> L1_BYPASS_CACHE_CONF {
        unsafe { <L1_BYPASS_CACHE_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - L1 Cache atomic feature configure register"]
    #[inline(always)]
    pub const fn l1_cache_atomic_conf(self) -> L1_CACHE_ATOMIC_CONF {
        unsafe { <L1_CACHE_ATOMIC_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - L1 instruction Cache CacheSize mode configure register"]
    #[inline(always)]
    pub const fn l1_icache_cachesize_conf(self) -> L1_ICACHE_CACHESIZE_CONF {
        unsafe { <L1_ICACHE_CACHESIZE_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - L1 instruction Cache BlockSize mode configure register"]
    #[inline(always)]
    pub const fn l1_icache_blocksize_conf(self) -> L1_ICACHE_BLOCKSIZE_CONF {
        unsafe { <L1_ICACHE_BLOCKSIZE_CONF>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - L1 data Cache CacheSize mode configure register"]
    #[inline(always)]
    pub const fn l1_dcache_cachesize_conf(self) -> L1_DCACHE_CACHESIZE_CONF {
        unsafe { <L1_DCACHE_CACHESIZE_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - L1 data Cache BlockSize mode configure register"]
    #[inline(always)]
    pub const fn l1_dcache_blocksize_conf(self) -> L1_DCACHE_BLOCKSIZE_CONF {
        unsafe { <L1_DCACHE_BLOCKSIZE_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Cache wrap around control register"]
    #[inline(always)]
    pub const fn l1_cache_wrap_around_ctrl(self) -> L1_CACHE_WRAP_AROUND_CTRL {
        unsafe { <L1_CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Cache tag memory power control register"]
    #[inline(always)]
    pub const fn l1_cache_tag_mem_power_ctrl(self) -> L1_CACHE_TAG_MEM_POWER_CTRL {
        unsafe { <L1_CACHE_TAG_MEM_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Cache data memory power control register"]
    #[inline(always)]
    pub const fn l1_cache_data_mem_power_ctrl(self) -> L1_CACHE_DATA_MEM_POWER_CTRL {
        unsafe { <L1_CACHE_DATA_MEM_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Cache Freeze control register"]
    #[inline(always)]
    pub const fn l1_cache_freeze_ctrl(self) -> L1_CACHE_FREEZE_CTRL {
        unsafe { <L1_CACHE_FREEZE_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Cache data memory access configure register"]
    #[inline(always)]
    pub const fn l1_cache_data_mem_acs_conf(self) -> L1_CACHE_DATA_MEM_ACS_CONF {
        unsafe { <L1_CACHE_DATA_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Cache tag memory access configure register"]
    #[inline(always)]
    pub const fn l1_cache_tag_mem_acs_conf(self) -> L1_CACHE_TAG_MEM_ACS_CONF {
        unsafe { <L1_CACHE_TAG_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - L1 instruction Cache 0 prelock configure register"]
    #[inline(always)]
    pub const fn l1_icache0_prelock_conf(self) -> L1_ICACHE0_PRELOCK_CONF {
        unsafe { <L1_ICACHE0_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - L1 instruction Cache 0 prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache0_prelock_sct0_addr(self) -> L1_ICACHE0_PRELOCK_SCT0_ADDR {
        unsafe { <L1_ICACHE0_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - L1 instruction Cache 0 prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache0_prelock_sct1_addr(self) -> L1_ICACHE0_PRELOCK_SCT1_ADDR {
        unsafe { <L1_ICACHE0_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - L1 instruction Cache 0 prelock section size configure register"]
    #[inline(always)]
    pub const fn l1_icache0_prelock_sct_size(self) -> L1_ICACHE0_PRELOCK_SCT_SIZE {
        unsafe { <L1_ICACHE0_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - L1 instruction Cache 1 prelock configure register"]
    #[inline(always)]
    pub const fn l1_icache1_prelock_conf(self) -> L1_ICACHE1_PRELOCK_CONF {
        unsafe { <L1_ICACHE1_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - L1 instruction Cache 1 prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache1_prelock_sct0_addr(self) -> L1_ICACHE1_PRELOCK_SCT0_ADDR {
        unsafe { <L1_ICACHE1_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - L1 instruction Cache 1 prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache1_prelock_sct1_addr(self) -> L1_ICACHE1_PRELOCK_SCT1_ADDR {
        unsafe { <L1_ICACHE1_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - L1 instruction Cache 1 prelock section size configure register"]
    #[inline(always)]
    pub const fn l1_icache1_prelock_sct_size(self) -> L1_ICACHE1_PRELOCK_SCT_SIZE {
        unsafe { <L1_ICACHE1_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - L1 instruction Cache 2 prelock configure register"]
    #[inline(always)]
    pub const fn l1_icache2_prelock_conf(self) -> L1_ICACHE2_PRELOCK_CONF {
        unsafe { <L1_ICACHE2_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - L1 instruction Cache 2 prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache2_prelock_sct0_addr(self) -> L1_ICACHE2_PRELOCK_SCT0_ADDR {
        unsafe { <L1_ICACHE2_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - L1 instruction Cache 2 prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache2_prelock_sct1_addr(self) -> L1_ICACHE2_PRELOCK_SCT1_ADDR {
        unsafe { <L1_ICACHE2_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - L1 instruction Cache 2 prelock section size configure register"]
    #[inline(always)]
    pub const fn l1_icache2_prelock_sct_size(self) -> L1_ICACHE2_PRELOCK_SCT_SIZE {
        unsafe { <L1_ICACHE2_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - L1 instruction Cache 3 prelock configure register"]
    #[inline(always)]
    pub const fn l1_icache3_prelock_conf(self) -> L1_ICACHE3_PRELOCK_CONF {
        unsafe { <L1_ICACHE3_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - L1 instruction Cache 3 prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache3_prelock_sct0_addr(self) -> L1_ICACHE3_PRELOCK_SCT0_ADDR {
        unsafe { <L1_ICACHE3_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - L1 instruction Cache 3 prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache3_prelock_sct1_addr(self) -> L1_ICACHE3_PRELOCK_SCT1_ADDR {
        unsafe { <L1_ICACHE3_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - L1 instruction Cache 3 prelock section size configure register"]
    #[inline(always)]
    pub const fn l1_icache3_prelock_sct_size(self) -> L1_ICACHE3_PRELOCK_SCT_SIZE {
        unsafe { <L1_ICACHE3_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - L1 data Cache prelock configure register"]
    #[inline(always)]
    pub const fn l1_dcache_prelock_conf(self) -> L1_DCACHE_PRELOCK_CONF {
        unsafe { <L1_DCACHE_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - L1 data Cache prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_prelock_sct0_addr(self) -> L1_DCACHE_PRELOCK_SCT0_ADDR {
        unsafe { <L1_DCACHE_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - L1 data Cache prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_prelock_sct1_addr(self) -> L1_DCACHE_PRELOCK_SCT1_ADDR {
        unsafe { <L1_DCACHE_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - L1 data Cache prelock section size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_prelock_sct_size(self) -> L1_DCACHE_PRELOCK_SCT_SIZE {
        unsafe { <L1_DCACHE_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Lock-class (manual lock) operation control register"]
    #[inline(always)]
    pub const fn lock_ctrl(self) -> LOCK_CTRL {
        unsafe { <LOCK_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Lock (manual lock) map configure register"]
    #[inline(always)]
    pub const fn lock_map(self) -> LOCK_MAP {
        unsafe { <LOCK_MAP>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Lock (manual lock) address configure register"]
    #[inline(always)]
    pub const fn lock_addr(self) -> LOCK_ADDR {
        unsafe { <LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Lock (manual lock) size configure register"]
    #[inline(always)]
    pub const fn lock_size(self) -> LOCK_SIZE {
        unsafe { <LOCK_SIZE>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Sync-class operation control register"]
    #[inline(always)]
    pub const fn sync_ctrl(self) -> SYNC_CTRL {
        unsafe { <SYNC_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Sync map configure register"]
    #[inline(always)]
    pub const fn sync_map(self) -> SYNC_MAP {
        unsafe { <SYNC_MAP>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Sync address configure register"]
    #[inline(always)]
    pub const fn sync_addr(self) -> SYNC_ADDR {
        unsafe { <SYNC_ADDR>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Sync size configure register"]
    #[inline(always)]
    pub const fn sync_size(self) -> SYNC_SIZE {
        unsafe { <SYNC_SIZE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - L1 instruction Cache 0 preload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache0_preload_ctrl(self) -> L1_ICACHE0_PRELOAD_CTRL {
        unsafe { <L1_ICACHE0_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - L1 instruction Cache 0 preload address configure register"]
    #[inline(always)]
    pub const fn l1_icache0_preload_addr(self) -> L1_ICACHE0_PRELOAD_ADDR {
        unsafe { <L1_ICACHE0_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - L1 instruction Cache 0 preload size configure register"]
    #[inline(always)]
    pub const fn l1_icache0_preload_size(self) -> L1_ICACHE0_PRELOAD_SIZE {
        unsafe { <L1_ICACHE0_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - L1 instruction Cache 1 preload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache1_preload_ctrl(self) -> L1_ICACHE1_PRELOAD_CTRL {
        unsafe { <L1_ICACHE1_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - L1 instruction Cache 1 preload address configure register"]
    #[inline(always)]
    pub const fn l1_icache1_preload_addr(self) -> L1_ICACHE1_PRELOAD_ADDR {
        unsafe { <L1_ICACHE1_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - L1 instruction Cache 1 preload size configure register"]
    #[inline(always)]
    pub const fn l1_icache1_preload_size(self) -> L1_ICACHE1_PRELOAD_SIZE {
        unsafe { <L1_ICACHE1_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - L1 instruction Cache 2 preload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache2_preload_ctrl(self) -> L1_ICACHE2_PRELOAD_CTRL {
        unsafe { <L1_ICACHE2_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - L1 instruction Cache 2 preload address configure register"]
    #[inline(always)]
    pub const fn l1_icache2_preload_addr(self) -> L1_ICACHE2_PRELOAD_ADDR {
        unsafe { <L1_ICACHE2_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - L1 instruction Cache 2 preload size configure register"]
    #[inline(always)]
    pub const fn l1_icache2_preload_size(self) -> L1_ICACHE2_PRELOAD_SIZE {
        unsafe { <L1_ICACHE2_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - L1 instruction Cache 3 preload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache3_preload_ctrl(self) -> L1_ICACHE3_PRELOAD_CTRL {
        unsafe { <L1_ICACHE3_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - L1 instruction Cache 3 preload address configure register"]
    #[inline(always)]
    pub const fn l1_icache3_preload_addr(self) -> L1_ICACHE3_PRELOAD_ADDR {
        unsafe { <L1_ICACHE3_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - L1 instruction Cache 3 preload size configure register"]
    #[inline(always)]
    pub const fn l1_icache3_preload_size(self) -> L1_ICACHE3_PRELOAD_SIZE {
        unsafe { <L1_ICACHE3_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - L1 data Cache preload-operation control register"]
    #[inline(always)]
    pub const fn l1_dcache_preload_ctrl(self) -> L1_DCACHE_PRELOAD_CTRL {
        unsafe { <L1_DCACHE_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - L1 data Cache preload address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_preload_addr(self) -> L1_DCACHE_PRELOAD_ADDR {
        unsafe { <L1_DCACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - L1 data Cache preload size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_preload_size(self) -> L1_DCACHE_PRELOAD_SIZE {
        unsafe { <L1_DCACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - L1 instruction Cache 0 autoload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache0_autoload_ctrl(self) -> L1_ICACHE0_AUTOLOAD_CTRL {
        unsafe { <L1_ICACHE0_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - L1 instruction Cache 0 autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache0_autoload_sct0_addr(self) -> L1_ICACHE0_AUTOLOAD_SCT0_ADDR {
        unsafe { <L1_ICACHE0_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - L1 instruction Cache 0 autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l1_icache0_autoload_sct0_size(self) -> L1_ICACHE0_AUTOLOAD_SCT0_SIZE {
        unsafe { <L1_ICACHE0_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - L1 instruction Cache 0 autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache0_autoload_sct1_addr(self) -> L1_ICACHE0_AUTOLOAD_SCT1_ADDR {
        unsafe { <L1_ICACHE0_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - L1 instruction Cache 0 autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_icache0_autoload_sct1_size(self) -> L1_ICACHE0_AUTOLOAD_SCT1_SIZE {
        unsafe { <L1_ICACHE0_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - L1 instruction Cache 1 autoload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache1_autoload_ctrl(self) -> L1_ICACHE1_AUTOLOAD_CTRL {
        unsafe { <L1_ICACHE1_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - L1 instruction Cache 1 autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache1_autoload_sct0_addr(self) -> L1_ICACHE1_AUTOLOAD_SCT0_ADDR {
        unsafe { <L1_ICACHE1_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - L1 instruction Cache 1 autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l1_icache1_autoload_sct0_size(self) -> L1_ICACHE1_AUTOLOAD_SCT0_SIZE {
        unsafe { <L1_ICACHE1_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - L1 instruction Cache 1 autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache1_autoload_sct1_addr(self) -> L1_ICACHE1_AUTOLOAD_SCT1_ADDR {
        unsafe { <L1_ICACHE1_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - L1 instruction Cache 1 autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_icache1_autoload_sct1_size(self) -> L1_ICACHE1_AUTOLOAD_SCT1_SIZE {
        unsafe { <L1_ICACHE1_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - L1 instruction Cache 2 autoload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache2_autoload_ctrl(self) -> L1_ICACHE2_AUTOLOAD_CTRL {
        unsafe { <L1_ICACHE2_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - L1 instruction Cache 2 autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache2_autoload_sct0_addr(self) -> L1_ICACHE2_AUTOLOAD_SCT0_ADDR {
        unsafe { <L1_ICACHE2_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - L1 instruction Cache 2 autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l1_icache2_autoload_sct0_size(self) -> L1_ICACHE2_AUTOLOAD_SCT0_SIZE {
        unsafe { <L1_ICACHE2_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - L1 instruction Cache 2 autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache2_autoload_sct1_addr(self) -> L1_ICACHE2_AUTOLOAD_SCT1_ADDR {
        unsafe { <L1_ICACHE2_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - L1 instruction Cache 2 autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_icache2_autoload_sct1_size(self) -> L1_ICACHE2_AUTOLOAD_SCT1_SIZE {
        unsafe { <L1_ICACHE2_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - L1 instruction Cache 3 autoload-operation control register"]
    #[inline(always)]
    pub const fn l1_icache3_autoload_ctrl(self) -> L1_ICACHE3_AUTOLOAD_CTRL {
        unsafe { <L1_ICACHE3_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - L1 instruction Cache 3 autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l1_icache3_autoload_sct0_addr(self) -> L1_ICACHE3_AUTOLOAD_SCT0_ADDR {
        unsafe { <L1_ICACHE3_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - L1 instruction Cache 3 autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l1_icache3_autoload_sct0_size(self) -> L1_ICACHE3_AUTOLOAD_SCT0_SIZE {
        unsafe { <L1_ICACHE3_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - L1 instruction Cache 3 autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_icache3_autoload_sct1_addr(self) -> L1_ICACHE3_AUTOLOAD_SCT1_ADDR {
        unsafe { <L1_ICACHE3_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - L1 instruction Cache 3 autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_icache3_autoload_sct1_size(self) -> L1_ICACHE3_AUTOLOAD_SCT1_SIZE {
        unsafe { <L1_ICACHE3_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - L1 data Cache autoload-operation control register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_ctrl(self) -> L1_DCACHE_AUTOLOAD_CTRL {
        unsafe { <L1_DCACHE_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - L1 data Cache autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct0_addr(self) -> L1_DCACHE_AUTOLOAD_SCT0_ADDR {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - L1 data Cache autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct0_size(self) -> L1_DCACHE_AUTOLOAD_SCT0_SIZE {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - L1 data Cache autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct1_addr(self) -> L1_DCACHE_AUTOLOAD_SCT1_ADDR {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - L1 data Cache autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct1_size(self) -> L1_DCACHE_AUTOLOAD_SCT1_SIZE {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - L1 data Cache autoload section 2 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct2_addr(self) -> L1_DCACHE_AUTOLOAD_SCT2_ADDR {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT2_ADDR>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - L1 data Cache autoload section 2 size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct2_size(self) -> L1_DCACHE_AUTOLOAD_SCT2_SIZE {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT2_SIZE>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - L1 data Cache autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct3_addr(self) -> L1_DCACHE_AUTOLOAD_SCT3_ADDR {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT3_ADDR>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - L1 data Cache autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l1_dcache_autoload_sct3_size(self) -> L1_DCACHE_AUTOLOAD_SCT3_SIZE {
        unsafe { <L1_DCACHE_AUTOLOAD_SCT3_SIZE>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Cache Access Counter Interrupt enable register"]
    #[inline(always)]
    pub const fn l1_cache_acs_cnt_int_ena(self) -> L1_CACHE_ACS_CNT_INT_ENA {
        unsafe { <L1_CACHE_ACS_CNT_INT_ENA>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Cache Access Counter Interrupt clear register"]
    #[inline(always)]
    pub const fn l1_cache_acs_cnt_int_clr(self) -> L1_CACHE_ACS_CNT_INT_CLR {
        unsafe { <L1_CACHE_ACS_CNT_INT_CLR>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Cache Access Counter Interrupt raw register"]
    #[inline(always)]
    pub const fn l1_cache_acs_cnt_int_raw(self) -> L1_CACHE_ACS_CNT_INT_RAW {
        unsafe { <L1_CACHE_ACS_CNT_INT_RAW>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Cache Access Counter Interrupt status register"]
    #[inline(always)]
    pub const fn l1_cache_acs_cnt_int_st(self) -> L1_CACHE_ACS_CNT_INT_ST {
        unsafe { <L1_CACHE_ACS_CNT_INT_ST>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Cache Access Fail Configuration register"]
    #[inline(always)]
    pub const fn l1_cache_acs_fail_ctrl(self) -> L1_CACHE_ACS_FAIL_CTRL {
        unsafe { <L1_CACHE_ACS_FAIL_CTRL>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn l1_cache_acs_fail_int_ena(self) -> L1_CACHE_ACS_FAIL_INT_ENA {
        unsafe { <L1_CACHE_ACS_FAIL_INT_ENA>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - L1-Cache Access Fail Interrupt clear register"]
    #[inline(always)]
    pub const fn l1_cache_acs_fail_int_clr(self) -> L1_CACHE_ACS_FAIL_INT_CLR {
        unsafe { <L1_CACHE_ACS_FAIL_INT_CLR>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Cache Access Fail Interrupt raw register"]
    #[inline(always)]
    pub const fn l1_cache_acs_fail_int_raw(self) -> L1_CACHE_ACS_FAIL_INT_RAW {
        unsafe { <L1_CACHE_ACS_FAIL_INT_RAW>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn l1_cache_acs_fail_int_st(self) -> L1_CACHE_ACS_FAIL_INT_ST {
        unsafe { <L1_CACHE_ACS_FAIL_INT_ST>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - Cache Access Counter enable and clear register"]
    #[inline(always)]
    pub const fn l1_cache_acs_cnt_ctrl(self) -> L1_CACHE_ACS_CNT_CTRL {
        unsafe { <L1_CACHE_ACS_CNT_CTRL>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - L1-ICache bus0 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus0_acs_hit_cnt(self) -> L1_IBUS0_ACS_HIT_CNT {
        unsafe { <L1_IBUS0_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - L1-ICache bus0 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus0_acs_miss_cnt(self) -> L1_IBUS0_ACS_MISS_CNT {
        unsafe { <L1_IBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - L1-ICache bus0 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus0_acs_conflict_cnt(self) -> L1_IBUS0_ACS_CONFLICT_CNT {
        unsafe { <L1_IBUS0_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - L1-ICache bus0 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus0_acs_nxtlvl_rd_cnt(self) -> L1_IBUS0_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_IBUS0_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - L1-ICache bus1 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus1_acs_hit_cnt(self) -> L1_IBUS1_ACS_HIT_CNT {
        unsafe { <L1_IBUS1_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - L1-ICache bus1 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus1_acs_miss_cnt(self) -> L1_IBUS1_ACS_MISS_CNT {
        unsafe { <L1_IBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - L1-ICache bus1 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus1_acs_conflict_cnt(self) -> L1_IBUS1_ACS_CONFLICT_CNT {
        unsafe { <L1_IBUS1_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - L1-ICache bus1 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus1_acs_nxtlvl_rd_cnt(self) -> L1_IBUS1_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_IBUS1_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - L1-ICache bus2 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus2_acs_hit_cnt(self) -> L1_IBUS2_ACS_HIT_CNT {
        unsafe { <L1_IBUS2_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - L1-ICache bus2 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus2_acs_miss_cnt(self) -> L1_IBUS2_ACS_MISS_CNT {
        unsafe { <L1_IBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - L1-ICache bus2 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus2_acs_conflict_cnt(self) -> L1_IBUS2_ACS_CONFLICT_CNT {
        unsafe { <L1_IBUS2_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - L1-ICache bus2 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus2_acs_nxtlvl_rd_cnt(self) -> L1_IBUS2_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_IBUS2_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - L1-ICache bus3 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus3_acs_hit_cnt(self) -> L1_IBUS3_ACS_HIT_CNT {
        unsafe { <L1_IBUS3_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - L1-ICache bus3 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus3_acs_miss_cnt(self) -> L1_IBUS3_ACS_MISS_CNT {
        unsafe { <L1_IBUS3_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - L1-ICache bus3 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus3_acs_conflict_cnt(self) -> L1_IBUS3_ACS_CONFLICT_CNT {
        unsafe { <L1_IBUS3_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - L1-ICache bus3 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_ibus3_acs_nxtlvl_rd_cnt(self) -> L1_IBUS3_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_IBUS3_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - L1-DCache bus0 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus0_acs_hit_cnt(self) -> L1_DBUS0_ACS_HIT_CNT {
        unsafe { <L1_DBUS0_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - L1-DCache bus0 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus0_acs_miss_cnt(self) -> L1_DBUS0_ACS_MISS_CNT {
        unsafe { <L1_DBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - L1-DCache bus0 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus0_acs_conflict_cnt(self) -> L1_DBUS0_ACS_CONFLICT_CNT {
        unsafe { <L1_DBUS0_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - L1-DCache bus0 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus0_acs_nxtlvl_rd_cnt(self) -> L1_DBUS0_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_DBUS0_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - L1-DCache bus0 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus0_acs_nxtlvl_wr_cnt(self) -> L1_DBUS0_ACS_NXTLVL_WR_CNT {
        unsafe { <L1_DBUS0_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - L1-DCache bus1 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus1_acs_hit_cnt(self) -> L1_DBUS1_ACS_HIT_CNT {
        unsafe { <L1_DBUS1_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - L1-DCache bus1 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus1_acs_miss_cnt(self) -> L1_DBUS1_ACS_MISS_CNT {
        unsafe { <L1_DBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - L1-DCache bus1 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus1_acs_conflict_cnt(self) -> L1_DBUS1_ACS_CONFLICT_CNT {
        unsafe { <L1_DBUS1_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - L1-DCache bus1 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus1_acs_nxtlvl_rd_cnt(self) -> L1_DBUS1_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_DBUS1_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - L1-DCache bus1 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus1_acs_nxtlvl_wr_cnt(self) -> L1_DBUS1_ACS_NXTLVL_WR_CNT {
        unsafe { <L1_DBUS1_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - L1-DCache bus2 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus2_acs_hit_cnt(self) -> L1_DBUS2_ACS_HIT_CNT {
        unsafe { <L1_DBUS2_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - L1-DCache bus2 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus2_acs_miss_cnt(self) -> L1_DBUS2_ACS_MISS_CNT {
        unsafe { <L1_DBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - L1-DCache bus2 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus2_acs_conflict_cnt(self) -> L1_DBUS2_ACS_CONFLICT_CNT {
        unsafe { <L1_DBUS2_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - L1-DCache bus2 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus2_acs_nxtlvl_rd_cnt(self) -> L1_DBUS2_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_DBUS2_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - L1-DCache bus2 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus2_acs_nxtlvl_wr_cnt(self) -> L1_DBUS2_ACS_NXTLVL_WR_CNT {
        unsafe { <L1_DBUS2_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - L1-DCache bus3 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus3_acs_hit_cnt(self) -> L1_DBUS3_ACS_HIT_CNT {
        unsafe { <L1_DBUS3_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - L1-DCache bus3 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus3_acs_miss_cnt(self) -> L1_DBUS3_ACS_MISS_CNT {
        unsafe { <L1_DBUS3_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - L1-DCache bus3 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus3_acs_conflict_cnt(self) -> L1_DBUS3_ACS_CONFLICT_CNT {
        unsafe { <L1_DBUS3_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - L1-DCache bus3 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus3_acs_nxtlvl_rd_cnt(self) -> L1_DBUS3_ACS_NXTLVL_RD_CNT {
        unsafe { <L1_DBUS3_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - L1-DCache bus3 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l1_dbus3_acs_nxtlvl_wr_cnt(self) -> L1_DBUS3_ACS_NXTLVL_WR_CNT {
        unsafe { <L1_DBUS3_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - L1-ICache0 Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l1_icache0_acs_fail_id_attr(self) -> L1_ICACHE0_ACS_FAIL_ID_ATTR {
        unsafe { <L1_ICACHE0_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - L1-ICache0 Access Fail Address information register"]
    #[inline(always)]
    pub const fn l1_icache0_acs_fail_addr(self) -> L1_ICACHE0_ACS_FAIL_ADDR {
        unsafe { <L1_ICACHE0_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - L1-ICache0 Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l1_icache1_acs_fail_id_attr(self) -> L1_ICACHE1_ACS_FAIL_ID_ATTR {
        unsafe { <L1_ICACHE1_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - L1-ICache0 Access Fail Address information register"]
    #[inline(always)]
    pub const fn l1_icache1_acs_fail_addr(self) -> L1_ICACHE1_ACS_FAIL_ADDR {
        unsafe { <L1_ICACHE1_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - L1-ICache0 Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l1_icache2_acs_fail_id_attr(self) -> L1_ICACHE2_ACS_FAIL_ID_ATTR {
        unsafe { <L1_ICACHE2_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - L1-ICache0 Access Fail Address information register"]
    #[inline(always)]
    pub const fn l1_icache2_acs_fail_addr(self) -> L1_ICACHE2_ACS_FAIL_ADDR {
        unsafe { <L1_ICACHE2_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - L1-ICache0 Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l1_icache3_acs_fail_id_attr(self) -> L1_ICACHE3_ACS_FAIL_ID_ATTR {
        unsafe { <L1_ICACHE3_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - L1-ICache0 Access Fail Address information register"]
    #[inline(always)]
    pub const fn l1_icache3_acs_fail_addr(self) -> L1_ICACHE3_ACS_FAIL_ADDR {
        unsafe { <L1_ICACHE3_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - L1-DCache Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l1_dcache_acs_fail_id_attr(self) -> L1_DCACHE_ACS_FAIL_ID_ATTR {
        unsafe { <L1_DCACHE_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - L1-DCache Access Fail Address information register"]
    #[inline(always)]
    pub const fn l1_dcache_acs_fail_addr(self) -> L1_DCACHE_ACS_FAIL_ADDR {
        unsafe { <L1_DCACHE_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - L1-Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn sync_l1_cache_preload_int_ena(self) -> SYNC_L1_CACHE_PRELOAD_INT_ENA {
        unsafe { <SYNC_L1_CACHE_PRELOAD_INT_ENA>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - Sync Preload operation Interrupt clear register"]
    #[inline(always)]
    pub const fn sync_l1_cache_preload_int_clr(self) -> SYNC_L1_CACHE_PRELOAD_INT_CLR {
        unsafe { <SYNC_L1_CACHE_PRELOAD_INT_CLR>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - Sync Preload operation Interrupt raw register"]
    #[inline(always)]
    pub const fn sync_l1_cache_preload_int_raw(self) -> SYNC_L1_CACHE_PRELOAD_INT_RAW {
        unsafe { <SYNC_L1_CACHE_PRELOAD_INT_RAW>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - L1-Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn sync_l1_cache_preload_int_st(self) -> SYNC_L1_CACHE_PRELOAD_INT_ST {
        unsafe { <SYNC_L1_CACHE_PRELOAD_INT_ST>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - Cache Sync/Preload Operation exception register"]
    #[inline(always)]
    pub const fn sync_l1_cache_preload_exception(self) -> SYNC_L1_CACHE_PRELOAD_EXCEPTION {
        unsafe { <SYNC_L1_CACHE_PRELOAD_EXCEPTION>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - Cache Sync Reset control register"]
    #[inline(always)]
    pub const fn l1_cache_sync_rst_ctrl(self) -> L1_CACHE_SYNC_RST_CTRL {
        unsafe { <L1_CACHE_SYNC_RST_CTRL>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - Cache Preload Reset control register"]
    #[inline(always)]
    pub const fn l1_cache_preload_rst_ctrl(self) -> L1_CACHE_PRELOAD_RST_CTRL {
        unsafe { <L1_CACHE_PRELOAD_RST_CTRL>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - Cache Autoload buffer clear control register"]
    #[inline(always)]
    pub const fn l1_cache_autoload_buf_clr_ctrl(self) -> L1_CACHE_AUTOLOAD_BUF_CLR_CTRL {
        unsafe { <L1_CACHE_AUTOLOAD_BUF_CLR_CTRL>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - Unallocate request buffer clear registers"]
    #[inline(always)]
    pub const fn l1_unallocate_buffer_clear(self) -> L1_UNALLOCATE_BUFFER_CLEAR {
        unsafe { <L1_UNALLOCATE_BUFFER_CLEAR>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - Cache Tag and Data memory Object control register"]
    #[inline(always)]
    pub const fn l1_cache_object_ctrl(self) -> L1_CACHE_OBJECT_CTRL {
        unsafe { <L1_CACHE_OBJECT_CTRL>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - Cache Tag and Data memory way register"]
    #[inline(always)]
    pub const fn l1_cache_way_object(self) -> L1_CACHE_WAY_OBJECT {
        unsafe { <L1_CACHE_WAY_OBJECT>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - Cache Vaddr register"]
    #[inline(always)]
    pub const fn l1_cache_vaddr(self) -> L1_CACHE_VADDR {
        unsafe { <L1_CACHE_VADDR>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - Cache Tag/data memory content register"]
    #[inline(always)]
    pub const fn l1_cache_debug_bus(self) -> L1_CACHE_DEBUG_BUS {
        unsafe { <L1_CACHE_DEBUG_BUS>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - USED TO SPLIT L1 CACHE AND L2 CACHE"]
    #[inline(always)]
    pub const fn level_split0(self) -> LEVEL_SPLIT0 {
        unsafe { <LEVEL_SPLIT0>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - L2 Cache(L2-Cache) control register"]
    #[inline(always)]
    pub const fn l2_cache_ctrl(self) -> L2_CACHE_CTRL {
        unsafe { <L2_CACHE_CTRL>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - Bypass Cache configure register"]
    #[inline(always)]
    pub const fn l2_bypass_cache_conf(self) -> L2_BYPASS_CACHE_CONF {
        unsafe { <L2_BYPASS_CACHE_CONF>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x278 - L2 Cache CacheSize mode configure register"]
    #[inline(always)]
    pub const fn l2_cache_cachesize_conf(self) -> L2_CACHE_CACHESIZE_CONF {
        unsafe { <L2_CACHE_CACHESIZE_CONF>::from_ptr(self.ptr.wrapping_add(632).cast()) }
    }
    #[doc = "0x27c - L2 Cache BlockSize mode configure register"]
    #[inline(always)]
    pub const fn l2_cache_blocksize_conf(self) -> L2_CACHE_BLOCKSIZE_CONF {
        unsafe { <L2_CACHE_BLOCKSIZE_CONF>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - Cache wrap around control register"]
    #[inline(always)]
    pub const fn l2_cache_wrap_around_ctrl(self) -> L2_CACHE_WRAP_AROUND_CTRL {
        unsafe { <L2_CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - Cache tag memory power control register"]
    #[inline(always)]
    pub const fn l2_cache_tag_mem_power_ctrl(self) -> L2_CACHE_TAG_MEM_POWER_CTRL {
        unsafe { <L2_CACHE_TAG_MEM_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - Cache data memory power control register"]
    #[inline(always)]
    pub const fn l2_cache_data_mem_power_ctrl(self) -> L2_CACHE_DATA_MEM_POWER_CTRL {
        unsafe { <L2_CACHE_DATA_MEM_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c - Cache Freeze control register"]
    #[inline(always)]
    pub const fn l2_cache_freeze_ctrl(self) -> L2_CACHE_FREEZE_CTRL {
        unsafe { <L2_CACHE_FREEZE_CTRL>::from_ptr(self.ptr.wrapping_add(652).cast()) }
    }
    #[doc = "0x290 - Cache data memory access configure register"]
    #[inline(always)]
    pub const fn l2_cache_data_mem_acs_conf(self) -> L2_CACHE_DATA_MEM_ACS_CONF {
        unsafe { <L2_CACHE_DATA_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - Cache tag memory access configure register"]
    #[inline(always)]
    pub const fn l2_cache_tag_mem_acs_conf(self) -> L2_CACHE_TAG_MEM_ACS_CONF {
        unsafe { <L2_CACHE_TAG_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - L2 Cache prelock configure register"]
    #[inline(always)]
    pub const fn l2_cache_prelock_conf(self) -> L2_CACHE_PRELOCK_CONF {
        unsafe { <L2_CACHE_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x29c - L2 Cache prelock section0 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_prelock_sct0_addr(self) -> L2_CACHE_PRELOCK_SCT0_ADDR {
        unsafe { <L2_CACHE_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(668).cast()) }
    }
    #[doc = "0x2a0 - L2 Cache prelock section1 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_prelock_sct1_addr(self) -> L2_CACHE_PRELOCK_SCT1_ADDR {
        unsafe { <L2_CACHE_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - L2 Cache prelock section size configure register"]
    #[inline(always)]
    pub const fn l2_cache_prelock_sct_size(self) -> L2_CACHE_PRELOCK_SCT_SIZE {
        unsafe { <L2_CACHE_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - L2 Cache preload-operation control register"]
    #[inline(always)]
    pub const fn l2_cache_preload_ctrl(self) -> L2_CACHE_PRELOAD_CTRL {
        unsafe { <L2_CACHE_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - L2 Cache preload address configure register"]
    #[inline(always)]
    pub const fn l2_cache_preload_addr(self) -> L2_CACHE_PRELOAD_ADDR {
        unsafe { <L2_CACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - L2 Cache preload size configure register"]
    #[inline(always)]
    pub const fn l2_cache_preload_size(self) -> L2_CACHE_PRELOAD_SIZE {
        unsafe { <L2_CACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - L2 Cache autoload-operation control register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_ctrl(self) -> L2_CACHE_AUTOLOAD_CTRL {
        unsafe { <L2_CACHE_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - L2 Cache autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct0_addr(self) -> L2_CACHE_AUTOLOAD_SCT0_ADDR {
        unsafe { <L2_CACHE_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2bc - L2 Cache autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct0_size(self) -> L2_CACHE_AUTOLOAD_SCT0_SIZE {
        unsafe { <L2_CACHE_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - L2 Cache autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct1_addr(self) -> L2_CACHE_AUTOLOAD_SCT1_ADDR {
        unsafe { <L2_CACHE_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - L2 Cache autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct1_size(self) -> L2_CACHE_AUTOLOAD_SCT1_SIZE {
        unsafe { <L2_CACHE_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - L2 Cache autoload section 2 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct2_addr(self) -> L2_CACHE_AUTOLOAD_SCT2_ADDR {
        unsafe { <L2_CACHE_AUTOLOAD_SCT2_ADDR>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - L2 Cache autoload section 2 size configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct2_size(self) -> L2_CACHE_AUTOLOAD_SCT2_SIZE {
        unsafe { <L2_CACHE_AUTOLOAD_SCT2_SIZE>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - L2 Cache autoload section 3 address configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct3_addr(self) -> L2_CACHE_AUTOLOAD_SCT3_ADDR {
        unsafe { <L2_CACHE_AUTOLOAD_SCT3_ADDR>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - L2 Cache autoload section 3 size configure register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_sct3_size(self) -> L2_CACHE_AUTOLOAD_SCT3_SIZE {
        unsafe { <L2_CACHE_AUTOLOAD_SCT3_SIZE>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - Cache Access Counter Interrupt enable register"]
    #[inline(always)]
    pub const fn l2_cache_acs_cnt_int_ena(self) -> L2_CACHE_ACS_CNT_INT_ENA {
        unsafe { <L2_CACHE_ACS_CNT_INT_ENA>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - Cache Access Counter Interrupt clear register"]
    #[inline(always)]
    pub const fn l2_cache_acs_cnt_int_clr(self) -> L2_CACHE_ACS_CNT_INT_CLR {
        unsafe { <L2_CACHE_ACS_CNT_INT_CLR>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - Cache Access Counter Interrupt raw register"]
    #[inline(always)]
    pub const fn l2_cache_acs_cnt_int_raw(self) -> L2_CACHE_ACS_CNT_INT_RAW {
        unsafe { <L2_CACHE_ACS_CNT_INT_RAW>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - Cache Access Counter Interrupt status register"]
    #[inline(always)]
    pub const fn l2_cache_acs_cnt_int_st(self) -> L2_CACHE_ACS_CNT_INT_ST {
        unsafe { <L2_CACHE_ACS_CNT_INT_ST>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - Cache Access Fail Configuration register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_ctrl(self) -> L2_CACHE_ACS_FAIL_CTRL {
        unsafe { <L2_CACHE_ACS_FAIL_CTRL>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_int_ena(self) -> L2_CACHE_ACS_FAIL_INT_ENA {
        unsafe { <L2_CACHE_ACS_FAIL_INT_ENA>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - L1-Cache Access Fail Interrupt clear register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_int_clr(self) -> L2_CACHE_ACS_FAIL_INT_CLR {
        unsafe { <L2_CACHE_ACS_FAIL_INT_CLR>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - Cache Access Fail Interrupt raw register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_int_raw(self) -> L2_CACHE_ACS_FAIL_INT_RAW {
        unsafe { <L2_CACHE_ACS_FAIL_INT_RAW>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_int_st(self) -> L2_CACHE_ACS_FAIL_INT_ST {
        unsafe { <L2_CACHE_ACS_FAIL_INT_ST>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - Cache Access Counter enable and clear register"]
    #[inline(always)]
    pub const fn l2_cache_acs_cnt_ctrl(self) -> L2_CACHE_ACS_CNT_CTRL {
        unsafe { <L2_CACHE_ACS_CNT_CTRL>::from_ptr(self.ptr.wrapping_add(764).cast()) }
    }
    #[doc = "0x300 - L2-Cache bus0 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus0_acs_hit_cnt(self) -> L2_IBUS0_ACS_HIT_CNT {
        unsafe { <L2_IBUS0_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x304 - L2-Cache bus0 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus0_acs_miss_cnt(self) -> L2_IBUS0_ACS_MISS_CNT {
        unsafe { <L2_IBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - L2-Cache bus0 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus0_acs_conflict_cnt(self) -> L2_IBUS0_ACS_CONFLICT_CNT {
        unsafe { <L2_IBUS0_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
    #[doc = "0x30c - L2-Cache bus0 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus0_acs_nxtlvl_rd_cnt(self) -> L2_IBUS0_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_IBUS0_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(780).cast()) }
    }
    #[doc = "0x310 - L2-Cache bus1 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus1_acs_hit_cnt(self) -> L2_IBUS1_ACS_HIT_CNT {
        unsafe { <L2_IBUS1_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(784).cast()) }
    }
    #[doc = "0x314 - L2-Cache bus1 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus1_acs_miss_cnt(self) -> L2_IBUS1_ACS_MISS_CNT {
        unsafe { <L2_IBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(788).cast()) }
    }
    #[doc = "0x318 - L2-Cache bus1 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus1_acs_conflict_cnt(self) -> L2_IBUS1_ACS_CONFLICT_CNT {
        unsafe { <L2_IBUS1_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(792).cast()) }
    }
    #[doc = "0x31c - L2-Cache bus1 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus1_acs_nxtlvl_rd_cnt(self) -> L2_IBUS1_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_IBUS1_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(796).cast()) }
    }
    #[doc = "0x320 - L2-Cache bus2 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus2_acs_hit_cnt(self) -> L2_IBUS2_ACS_HIT_CNT {
        unsafe { <L2_IBUS2_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(800).cast()) }
    }
    #[doc = "0x324 - L2-Cache bus2 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus2_acs_miss_cnt(self) -> L2_IBUS2_ACS_MISS_CNT {
        unsafe { <L2_IBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(804).cast()) }
    }
    #[doc = "0x328 - L2-Cache bus2 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus2_acs_conflict_cnt(self) -> L2_IBUS2_ACS_CONFLICT_CNT {
        unsafe { <L2_IBUS2_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(808).cast()) }
    }
    #[doc = "0x32c - L2-Cache bus2 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus2_acs_nxtlvl_rd_cnt(self) -> L2_IBUS2_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_IBUS2_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(812).cast()) }
    }
    #[doc = "0x330 - L2-Cache bus3 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus3_acs_hit_cnt(self) -> L2_IBUS3_ACS_HIT_CNT {
        unsafe { <L2_IBUS3_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(816).cast()) }
    }
    #[doc = "0x334 - L2-Cache bus3 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus3_acs_miss_cnt(self) -> L2_IBUS3_ACS_MISS_CNT {
        unsafe { <L2_IBUS3_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(820).cast()) }
    }
    #[doc = "0x338 - L2-Cache bus3 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus3_acs_conflict_cnt(self) -> L2_IBUS3_ACS_CONFLICT_CNT {
        unsafe { <L2_IBUS3_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(824).cast()) }
    }
    #[doc = "0x33c - L2-Cache bus3 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_ibus3_acs_nxtlvl_rd_cnt(self) -> L2_IBUS3_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_IBUS3_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(828).cast()) }
    }
    #[doc = "0x340 - L2-Cache bus0 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus0_acs_hit_cnt(self) -> L2_DBUS0_ACS_HIT_CNT {
        unsafe { <L2_DBUS0_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(832).cast()) }
    }
    #[doc = "0x344 - L2-Cache bus0 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus0_acs_miss_cnt(self) -> L2_DBUS0_ACS_MISS_CNT {
        unsafe { <L2_DBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(836).cast()) }
    }
    #[doc = "0x348 - L2-Cache bus0 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus0_acs_conflict_cnt(self) -> L2_DBUS0_ACS_CONFLICT_CNT {
        unsafe { <L2_DBUS0_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(840).cast()) }
    }
    #[doc = "0x34c - L2-Cache bus0 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus0_acs_nxtlvl_rd_cnt(self) -> L2_DBUS0_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_DBUS0_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(844).cast()) }
    }
    #[doc = "0x350 - L2-Cache bus0 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus0_acs_nxtlvl_wr_cnt(self) -> L2_DBUS0_ACS_NXTLVL_WR_CNT {
        unsafe { <L2_DBUS0_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(848).cast()) }
    }
    #[doc = "0x354 - L2-Cache bus1 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus1_acs_hit_cnt(self) -> L2_DBUS1_ACS_HIT_CNT {
        unsafe { <L2_DBUS1_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - L2-Cache bus1 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus1_acs_miss_cnt(self) -> L2_DBUS1_ACS_MISS_CNT {
        unsafe { <L2_DBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x35c - L2-Cache bus1 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus1_acs_conflict_cnt(self) -> L2_DBUS1_ACS_CONFLICT_CNT {
        unsafe { <L2_DBUS1_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(860).cast()) }
    }
    #[doc = "0x360 - L2-Cache bus1 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus1_acs_nxtlvl_rd_cnt(self) -> L2_DBUS1_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_DBUS1_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(864).cast()) }
    }
    #[doc = "0x364 - L2-Cache bus1 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus1_acs_nxtlvl_wr_cnt(self) -> L2_DBUS1_ACS_NXTLVL_WR_CNT {
        unsafe { <L2_DBUS1_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(868).cast()) }
    }
    #[doc = "0x368 - L2-Cache bus2 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus2_acs_hit_cnt(self) -> L2_DBUS2_ACS_HIT_CNT {
        unsafe { <L2_DBUS2_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(872).cast()) }
    }
    #[doc = "0x36c - L2-Cache bus2 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus2_acs_miss_cnt(self) -> L2_DBUS2_ACS_MISS_CNT {
        unsafe { <L2_DBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(876).cast()) }
    }
    #[doc = "0x370 - L2-Cache bus2 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus2_acs_conflict_cnt(self) -> L2_DBUS2_ACS_CONFLICT_CNT {
        unsafe { <L2_DBUS2_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(880).cast()) }
    }
    #[doc = "0x374 - L2-Cache bus2 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus2_acs_nxtlvl_rd_cnt(self) -> L2_DBUS2_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_DBUS2_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(884).cast()) }
    }
    #[doc = "0x378 - L2-Cache bus2 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus2_acs_nxtlvl_wr_cnt(self) -> L2_DBUS2_ACS_NXTLVL_WR_CNT {
        unsafe { <L2_DBUS2_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(888).cast()) }
    }
    #[doc = "0x37c - L2-Cache bus3 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus3_acs_hit_cnt(self) -> L2_DBUS3_ACS_HIT_CNT {
        unsafe { <L2_DBUS3_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - L2-Cache bus3 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus3_acs_miss_cnt(self) -> L2_DBUS3_ACS_MISS_CNT {
        unsafe { <L2_DBUS3_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x384 - L2-Cache bus3 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus3_acs_conflict_cnt(self) -> L2_DBUS3_ACS_CONFLICT_CNT {
        unsafe { <L2_DBUS3_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(900).cast()) }
    }
    #[doc = "0x388 - L2-Cache bus3 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus3_acs_nxtlvl_rd_cnt(self) -> L2_DBUS3_ACS_NXTLVL_RD_CNT {
        unsafe { <L2_DBUS3_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(904).cast()) }
    }
    #[doc = "0x38c - L2-Cache bus3 WB-Access Counter register"]
    #[inline(always)]
    pub const fn l2_dbus3_acs_nxtlvl_wr_cnt(self) -> L2_DBUS3_ACS_NXTLVL_WR_CNT {
        unsafe { <L2_DBUS3_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(908).cast()) }
    }
    #[doc = "0x390 - L2-Cache Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_id_attr(self) -> L2_CACHE_ACS_FAIL_ID_ATTR {
        unsafe { <L2_CACHE_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(912).cast()) }
    }
    #[doc = "0x394 - L2-Cache Access Fail Address information register"]
    #[inline(always)]
    pub const fn l2_cache_acs_fail_addr(self) -> L2_CACHE_ACS_FAIL_ADDR {
        unsafe { <L2_CACHE_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(916).cast()) }
    }
    #[doc = "0x398 - L1-Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn l2_cache_sync_preload_int_ena(self) -> L2_CACHE_SYNC_PRELOAD_INT_ENA {
        unsafe { <L2_CACHE_SYNC_PRELOAD_INT_ENA>::from_ptr(self.ptr.wrapping_add(920).cast()) }
    }
    #[doc = "0x39c - Sync Preload operation Interrupt clear register"]
    #[inline(always)]
    pub const fn l2_cache_sync_preload_int_clr(self) -> L2_CACHE_SYNC_PRELOAD_INT_CLR {
        unsafe { <L2_CACHE_SYNC_PRELOAD_INT_CLR>::from_ptr(self.ptr.wrapping_add(924).cast()) }
    }
    #[doc = "0x3a0 - Sync Preload operation Interrupt raw register"]
    #[inline(always)]
    pub const fn l2_cache_sync_preload_int_raw(self) -> L2_CACHE_SYNC_PRELOAD_INT_RAW {
        unsafe { <L2_CACHE_SYNC_PRELOAD_INT_RAW>::from_ptr(self.ptr.wrapping_add(928).cast()) }
    }
    #[doc = "0x3a4 - L1-Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn l2_cache_sync_preload_int_st(self) -> L2_CACHE_SYNC_PRELOAD_INT_ST {
        unsafe { <L2_CACHE_SYNC_PRELOAD_INT_ST>::from_ptr(self.ptr.wrapping_add(932).cast()) }
    }
    #[doc = "0x3a8 - Cache Sync/Preload Operation exception register"]
    #[inline(always)]
    pub const fn l2_cache_sync_preload_exception(self) -> L2_CACHE_SYNC_PRELOAD_EXCEPTION {
        unsafe { <L2_CACHE_SYNC_PRELOAD_EXCEPTION>::from_ptr(self.ptr.wrapping_add(936).cast()) }
    }
    #[doc = "0x3ac - Cache Sync Reset control register"]
    #[inline(always)]
    pub const fn l2_cache_sync_rst_ctrl(self) -> L2_CACHE_SYNC_RST_CTRL {
        unsafe { <L2_CACHE_SYNC_RST_CTRL>::from_ptr(self.ptr.wrapping_add(940).cast()) }
    }
    #[doc = "0x3b0 - Cache Preload Reset control register"]
    #[inline(always)]
    pub const fn l2_cache_preload_rst_ctrl(self) -> L2_CACHE_PRELOAD_RST_CTRL {
        unsafe { <L2_CACHE_PRELOAD_RST_CTRL>::from_ptr(self.ptr.wrapping_add(944).cast()) }
    }
    #[doc = "0x3b4 - Cache Autoload buffer clear control register"]
    #[inline(always)]
    pub const fn l2_cache_autoload_buf_clr_ctrl(self) -> L2_CACHE_AUTOLOAD_BUF_CLR_CTRL {
        unsafe { <L2_CACHE_AUTOLOAD_BUF_CLR_CTRL>::from_ptr(self.ptr.wrapping_add(948).cast()) }
    }
    #[doc = "0x3b8 - Unallocate request buffer clear registers"]
    #[inline(always)]
    pub const fn l2_unallocate_buffer_clear(self) -> L2_UNALLOCATE_BUFFER_CLEAR {
        unsafe { <L2_UNALLOCATE_BUFFER_CLEAR>::from_ptr(self.ptr.wrapping_add(952).cast()) }
    }
    #[doc = "0x3bc - L2 cache access attribute control register"]
    #[inline(always)]
    pub const fn l2_cache_access_attr_ctrl(self) -> L2_CACHE_ACCESS_ATTR_CTRL {
        unsafe { <L2_CACHE_ACCESS_ATTR_CTRL>::from_ptr(self.ptr.wrapping_add(956).cast()) }
    }
    #[doc = "0x3c0 - Cache Tag and Data memory Object control register"]
    #[inline(always)]
    pub const fn l2_cache_object_ctrl(self) -> L2_CACHE_OBJECT_CTRL {
        unsafe { <L2_CACHE_OBJECT_CTRL>::from_ptr(self.ptr.wrapping_add(960).cast()) }
    }
    #[doc = "0x3c4 - Cache Tag and Data memory way register"]
    #[inline(always)]
    pub const fn l2_cache_way_object(self) -> L2_CACHE_WAY_OBJECT {
        unsafe { <L2_CACHE_WAY_OBJECT>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - Cache Vaddr register"]
    #[inline(always)]
    pub const fn l2_cache_vaddr(self) -> L2_CACHE_VADDR {
        unsafe { <L2_CACHE_VADDR>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3cc - Cache Tag/data memory content register"]
    #[inline(always)]
    pub const fn l2_cache_debug_bus(self) -> L2_CACHE_DEBUG_BUS {
        unsafe { <L2_CACHE_DEBUG_BUS>::from_ptr(self.ptr.wrapping_add(972).cast()) }
    }
    #[doc = "0x3d0 - USED TO SPLIT L1 CACHE AND L2 CACHE"]
    #[inline(always)]
    pub const fn level_split1(self) -> LEVEL_SPLIT1 {
        unsafe { <LEVEL_SPLIT1>::from_ptr(self.ptr.wrapping_add(976).cast()) }
    }
    #[doc = "0x3d4 - Clock gate control register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(980).cast()) }
    }
    #[doc = "0x3d8 - Cache redundancy signal 0 register"]
    #[inline(always)]
    pub const fn redundancy_sig0(self) -> REDUNDANCY_SIG0 {
        unsafe { <REDUNDANCY_SIG0>::from_ptr(self.ptr.wrapping_add(984).cast()) }
    }
    #[doc = "0x3dc - Cache redundancy signal 1 register"]
    #[inline(always)]
    pub const fn redundancy_sig1(self) -> REDUNDANCY_SIG1 {
        unsafe { <REDUNDANCY_SIG1>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x3e0 - Cache redundancy signal 2 register"]
    #[inline(always)]
    pub const fn redundancy_sig2(self) -> REDUNDANCY_SIG2 {
        unsafe { <REDUNDANCY_SIG2>::from_ptr(self.ptr.wrapping_add(992).cast()) }
    }
    #[doc = "0x3e4 - Cache redundancy signal 3 register"]
    #[inline(always)]
    pub const fn redundancy_sig3(self) -> REDUNDANCY_SIG3 {
        unsafe { <REDUNDANCY_SIG3>::from_ptr(self.ptr.wrapping_add(996).cast()) }
    }
    #[doc = "0x3e8 - Cache redundancy signal 0 register"]
    #[inline(always)]
    pub const fn redundancy_sig4(self) -> REDUNDANCY_SIG4 {
        unsafe { <REDUNDANCY_SIG4>::from_ptr(self.ptr.wrapping_add(1000).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "L1 instruction Cache(L1-ICache) control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache_ctrl::R), [`W`](l1_icache_ctrl::W)."]
pub type L1_ICACHE_CTRL = crate::Reg<l1_icache_ctrl::L1_ICACHE_CTRL_SPEC>;
#[doc = "L1 instruction Cache(L1-ICache) control register"]
pub mod l1_icache_ctrl;
#[doc = "L1 data Cache(L1-DCache) control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_ctrl::R), [`W`](l1_dcache_ctrl::W)."]
pub type L1_DCACHE_CTRL = crate::Reg<l1_dcache_ctrl::L1_DCACHE_CTRL_SPEC>;
#[doc = "L1 data Cache(L1-DCache) control register"]
pub mod l1_dcache_ctrl;
#[doc = "Bypass Cache configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_bypass_cache_conf::R), [`W`](l1_bypass_cache_conf::W)."]
pub type L1_BYPASS_CACHE_CONF = crate::Reg<l1_bypass_cache_conf::L1_BYPASS_CACHE_CONF_SPEC>;
#[doc = "Bypass Cache configure register"]
pub mod l1_bypass_cache_conf;
#[doc = "L1 Cache atomic feature configure register\n\nRead-write, reset value `0x01`. Fields: [`R`](l1_cache_atomic_conf::R), [`W`](l1_cache_atomic_conf::W)."]
pub type L1_CACHE_ATOMIC_CONF = crate::Reg<l1_cache_atomic_conf::L1_CACHE_ATOMIC_CONF_SPEC>;
#[doc = "L1 Cache atomic feature configure register"]
pub mod l1_cache_atomic_conf;
#[doc = "L1 instruction Cache CacheSize mode configure register\n\nRead-only, reset value `0x40`. Fields: [`R`](l1_icache_cachesize_conf::R)."]
pub type L1_ICACHE_CACHESIZE_CONF =
    crate::Reg<l1_icache_cachesize_conf::L1_ICACHE_CACHESIZE_CONF_SPEC>;
#[doc = "L1 instruction Cache CacheSize mode configure register"]
pub mod l1_icache_cachesize_conf;
#[doc = "L1 instruction Cache BlockSize mode configure register\n\nRead-only, reset value `0x08`. Fields: [`R`](l1_icache_blocksize_conf::R)."]
pub type L1_ICACHE_BLOCKSIZE_CONF =
    crate::Reg<l1_icache_blocksize_conf::L1_ICACHE_BLOCKSIZE_CONF_SPEC>;
#[doc = "L1 instruction Cache BlockSize mode configure register"]
pub mod l1_icache_blocksize_conf;
#[doc = "L1 data Cache CacheSize mode configure register\n\nRead-only, reset value `0x0100`. Fields: [`R`](l1_dcache_cachesize_conf::R)."]
pub type L1_DCACHE_CACHESIZE_CONF =
    crate::Reg<l1_dcache_cachesize_conf::L1_DCACHE_CACHESIZE_CONF_SPEC>;
#[doc = "L1 data Cache CacheSize mode configure register"]
pub mod l1_dcache_cachesize_conf;
#[doc = "L1 data Cache BlockSize mode configure register\n\nRead-only, reset value `0x08`. Fields: [`R`](l1_dcache_blocksize_conf::R)."]
pub type L1_DCACHE_BLOCKSIZE_CONF =
    crate::Reg<l1_dcache_blocksize_conf::L1_DCACHE_BLOCKSIZE_CONF_SPEC>;
#[doc = "L1 data Cache BlockSize mode configure register"]
pub mod l1_dcache_blocksize_conf;
#[doc = "Cache wrap around control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_wrap_around_ctrl::R), [`W`](l1_cache_wrap_around_ctrl::W)."]
pub type L1_CACHE_WRAP_AROUND_CTRL =
    crate::Reg<l1_cache_wrap_around_ctrl::L1_CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "Cache wrap around control register"]
pub mod l1_cache_wrap_around_ctrl;
#[doc = "Cache tag memory power control register\n\nRead-write, reset value `0x0005_5555`. Fields: [`R`](l1_cache_tag_mem_power_ctrl::R), [`W`](l1_cache_tag_mem_power_ctrl::W)."]
pub type L1_CACHE_TAG_MEM_POWER_CTRL =
    crate::Reg<l1_cache_tag_mem_power_ctrl::L1_CACHE_TAG_MEM_POWER_CTRL_SPEC>;
#[doc = "Cache tag memory power control register"]
pub mod l1_cache_tag_mem_power_ctrl;
#[doc = "Cache data memory power control register\n\nRead-write, reset value `0x0005_5555`. Fields: [`R`](l1_cache_data_mem_power_ctrl::R), [`W`](l1_cache_data_mem_power_ctrl::W)."]
pub type L1_CACHE_DATA_MEM_POWER_CTRL =
    crate::Reg<l1_cache_data_mem_power_ctrl::L1_CACHE_DATA_MEM_POWER_CTRL_SPEC>;
#[doc = "Cache data memory power control register"]
pub mod l1_cache_data_mem_power_ctrl;
#[doc = "Cache Freeze control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_freeze_ctrl::R), [`W`](l1_cache_freeze_ctrl::W)."]
pub type L1_CACHE_FREEZE_CTRL = crate::Reg<l1_cache_freeze_ctrl::L1_CACHE_FREEZE_CTRL_SPEC>;
#[doc = "Cache Freeze control register"]
pub mod l1_cache_freeze_ctrl;
#[doc = "Cache data memory access configure register\n\nRead-write, reset value `0x0003_3333`. Fields: [`R`](l1_cache_data_mem_acs_conf::R), [`W`](l1_cache_data_mem_acs_conf::W)."]
pub type L1_CACHE_DATA_MEM_ACS_CONF =
    crate::Reg<l1_cache_data_mem_acs_conf::L1_CACHE_DATA_MEM_ACS_CONF_SPEC>;
#[doc = "Cache data memory access configure register"]
pub mod l1_cache_data_mem_acs_conf;
#[doc = "Cache tag memory access configure register\n\nRead-write, reset value `0x0003_3333`. Fields: [`R`](l1_cache_tag_mem_acs_conf::R), [`W`](l1_cache_tag_mem_acs_conf::W)."]
pub type L1_CACHE_TAG_MEM_ACS_CONF =
    crate::Reg<l1_cache_tag_mem_acs_conf::L1_CACHE_TAG_MEM_ACS_CONF_SPEC>;
#[doc = "Cache tag memory access configure register"]
pub mod l1_cache_tag_mem_acs_conf;
#[doc = "L1 instruction Cache 0 prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_prelock_conf::R), [`W`](l1_icache0_prelock_conf::W)."]
pub type L1_ICACHE0_PRELOCK_CONF =
    crate::Reg<l1_icache0_prelock_conf::L1_ICACHE0_PRELOCK_CONF_SPEC>;
#[doc = "L1 instruction Cache 0 prelock configure register"]
pub mod l1_icache0_prelock_conf;
#[doc = "L1 instruction Cache 0 prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_prelock_sct0_addr::R), [`W`](l1_icache0_prelock_sct0_addr::W)."]
pub type L1_ICACHE0_PRELOCK_SCT0_ADDR =
    crate::Reg<l1_icache0_prelock_sct0_addr::L1_ICACHE0_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 0 prelock section0 address configure register"]
pub mod l1_icache0_prelock_sct0_addr;
#[doc = "L1 instruction Cache 0 prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_prelock_sct1_addr::R), [`W`](l1_icache0_prelock_sct1_addr::W)."]
pub type L1_ICACHE0_PRELOCK_SCT1_ADDR =
    crate::Reg<l1_icache0_prelock_sct1_addr::L1_ICACHE0_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 0 prelock section1 address configure register"]
pub mod l1_icache0_prelock_sct1_addr;
#[doc = "L1 instruction Cache 0 prelock section size configure register\n\nRead-write, reset value `0x3fff_3fff`. Fields: [`R`](l1_icache0_prelock_sct_size::R), [`W`](l1_icache0_prelock_sct_size::W)."]
pub type L1_ICACHE0_PRELOCK_SCT_SIZE =
    crate::Reg<l1_icache0_prelock_sct_size::L1_ICACHE0_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L1 instruction Cache 0 prelock section size configure register"]
pub mod l1_icache0_prelock_sct_size;
#[doc = "L1 instruction Cache 1 prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_prelock_conf::R), [`W`](l1_icache1_prelock_conf::W)."]
pub type L1_ICACHE1_PRELOCK_CONF =
    crate::Reg<l1_icache1_prelock_conf::L1_ICACHE1_PRELOCK_CONF_SPEC>;
#[doc = "L1 instruction Cache 1 prelock configure register"]
pub mod l1_icache1_prelock_conf;
#[doc = "L1 instruction Cache 1 prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_prelock_sct0_addr::R), [`W`](l1_icache1_prelock_sct0_addr::W)."]
pub type L1_ICACHE1_PRELOCK_SCT0_ADDR =
    crate::Reg<l1_icache1_prelock_sct0_addr::L1_ICACHE1_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 1 prelock section0 address configure register"]
pub mod l1_icache1_prelock_sct0_addr;
#[doc = "L1 instruction Cache 1 prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_prelock_sct1_addr::R), [`W`](l1_icache1_prelock_sct1_addr::W)."]
pub type L1_ICACHE1_PRELOCK_SCT1_ADDR =
    crate::Reg<l1_icache1_prelock_sct1_addr::L1_ICACHE1_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 1 prelock section1 address configure register"]
pub mod l1_icache1_prelock_sct1_addr;
#[doc = "L1 instruction Cache 1 prelock section size configure register\n\nRead-write, reset value `0x3fff_3fff`. Fields: [`R`](l1_icache1_prelock_sct_size::R), [`W`](l1_icache1_prelock_sct_size::W)."]
pub type L1_ICACHE1_PRELOCK_SCT_SIZE =
    crate::Reg<l1_icache1_prelock_sct_size::L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L1 instruction Cache 1 prelock section size configure register"]
pub mod l1_icache1_prelock_sct_size;
#[doc = "L1 instruction Cache 2 prelock configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_prelock_conf::R)."]
pub type L1_ICACHE2_PRELOCK_CONF =
    crate::Reg<l1_icache2_prelock_conf::L1_ICACHE2_PRELOCK_CONF_SPEC>;
#[doc = "L1 instruction Cache 2 prelock configure register"]
pub mod l1_icache2_prelock_conf;
#[doc = "L1 instruction Cache 2 prelock section0 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_prelock_sct0_addr::R)."]
pub type L1_ICACHE2_PRELOCK_SCT0_ADDR =
    crate::Reg<l1_icache2_prelock_sct0_addr::L1_ICACHE2_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 2 prelock section0 address configure register"]
pub mod l1_icache2_prelock_sct0_addr;
#[doc = "L1 instruction Cache 2 prelock section1 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_prelock_sct1_addr::R)."]
pub type L1_ICACHE2_PRELOCK_SCT1_ADDR =
    crate::Reg<l1_icache2_prelock_sct1_addr::L1_ICACHE2_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 2 prelock section1 address configure register"]
pub mod l1_icache2_prelock_sct1_addr;
#[doc = "L1 instruction Cache 2 prelock section size configure register\n\nRead-only, reset value `0x3fff_3fff`. Fields: [`R`](l1_icache2_prelock_sct_size::R)."]
pub type L1_ICACHE2_PRELOCK_SCT_SIZE =
    crate::Reg<l1_icache2_prelock_sct_size::L1_ICACHE2_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L1 instruction Cache 2 prelock section size configure register"]
pub mod l1_icache2_prelock_sct_size;
#[doc = "L1 instruction Cache 3 prelock configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_prelock_conf::R)."]
pub type L1_ICACHE3_PRELOCK_CONF =
    crate::Reg<l1_icache3_prelock_conf::L1_ICACHE3_PRELOCK_CONF_SPEC>;
#[doc = "L1 instruction Cache 3 prelock configure register"]
pub mod l1_icache3_prelock_conf;
#[doc = "L1 instruction Cache 3 prelock section0 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_prelock_sct0_addr::R)."]
pub type L1_ICACHE3_PRELOCK_SCT0_ADDR =
    crate::Reg<l1_icache3_prelock_sct0_addr::L1_ICACHE3_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 3 prelock section0 address configure register"]
pub mod l1_icache3_prelock_sct0_addr;
#[doc = "L1 instruction Cache 3 prelock section1 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_prelock_sct1_addr::R)."]
pub type L1_ICACHE3_PRELOCK_SCT1_ADDR =
    crate::Reg<l1_icache3_prelock_sct1_addr::L1_ICACHE3_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 3 prelock section1 address configure register"]
pub mod l1_icache3_prelock_sct1_addr;
#[doc = "L1 instruction Cache 3 prelock section size configure register\n\nRead-only, reset value `0x3fff_3fff`. Fields: [`R`](l1_icache3_prelock_sct_size::R)."]
pub type L1_ICACHE3_PRELOCK_SCT_SIZE =
    crate::Reg<l1_icache3_prelock_sct_size::L1_ICACHE3_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L1 instruction Cache 3 prelock section size configure register"]
pub mod l1_icache3_prelock_sct_size;
#[doc = "L1 data Cache prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_prelock_conf::R), [`W`](l1_dcache_prelock_conf::W)."]
pub type L1_DCACHE_PRELOCK_CONF = crate::Reg<l1_dcache_prelock_conf::L1_DCACHE_PRELOCK_CONF_SPEC>;
#[doc = "L1 data Cache prelock configure register"]
pub mod l1_dcache_prelock_conf;
#[doc = "L1 data Cache prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_prelock_sct0_addr::R), [`W`](l1_dcache_prelock_sct0_addr::W)."]
pub type L1_DCACHE_PRELOCK_SCT0_ADDR =
    crate::Reg<l1_dcache_prelock_sct0_addr::L1_DCACHE_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L1 data Cache prelock section0 address configure register"]
pub mod l1_dcache_prelock_sct0_addr;
#[doc = "L1 data Cache prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_prelock_sct1_addr::R), [`W`](l1_dcache_prelock_sct1_addr::W)."]
pub type L1_DCACHE_PRELOCK_SCT1_ADDR =
    crate::Reg<l1_dcache_prelock_sct1_addr::L1_DCACHE_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L1 data Cache prelock section1 address configure register"]
pub mod l1_dcache_prelock_sct1_addr;
#[doc = "L1 data Cache prelock section size configure register\n\nRead-write, reset value `0x3fff_3fff`. Fields: [`R`](l1_dcache_prelock_sct_size::R), [`W`](l1_dcache_prelock_sct_size::W)."]
pub type L1_DCACHE_PRELOCK_SCT_SIZE =
    crate::Reg<l1_dcache_prelock_sct_size::L1_DCACHE_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L1 data Cache prelock section size configure register"]
pub mod l1_dcache_prelock_sct_size;
#[doc = "Lock-class (manual lock) operation control register\n\nRead-write, reset value `0x04`. Fields: [`R`](lock_ctrl::R), [`W`](lock_ctrl::W)."]
pub type LOCK_CTRL = crate::Reg<lock_ctrl::LOCK_CTRL_SPEC>;
#[doc = "Lock-class (manual lock) operation control register"]
pub mod lock_ctrl;
#[doc = "Lock (manual lock) map configure register\n\nRead-write, reset value `0`. Fields: [`R`](lock_map::R), [`W`](lock_map::W)."]
pub type LOCK_MAP = crate::Reg<lock_map::LOCK_MAP_SPEC>;
#[doc = "Lock (manual lock) map configure register"]
pub mod lock_map;
#[doc = "Lock (manual lock) address configure register\n\nRead-write, reset value `0`. Fields: [`R`](lock_addr::R), [`W`](lock_addr::W)."]
pub type LOCK_ADDR = crate::Reg<lock_addr::LOCK_ADDR_SPEC>;
#[doc = "Lock (manual lock) address configure register"]
pub mod lock_addr;
#[doc = "Lock (manual lock) size configure register\n\nRead-write, reset value `0`. Fields: [`R`](lock_size::R), [`W`](lock_size::W)."]
pub type LOCK_SIZE = crate::Reg<lock_size::LOCK_SIZE_SPEC>;
#[doc = "Lock (manual lock) size configure register"]
pub mod lock_size;
#[doc = "Sync-class operation control register\n\nRead-write, reset value `0x01`. Fields: [`R`](sync_ctrl::R), [`W`](sync_ctrl::W)."]
pub type SYNC_CTRL = crate::Reg<sync_ctrl::SYNC_CTRL_SPEC>;
#[doc = "Sync-class operation control register"]
pub mod sync_ctrl;
#[doc = "Sync map configure register\n\nRead-write, reset value `0x1f`. Fields: [`R`](sync_map::R), [`W`](sync_map::W)."]
pub type SYNC_MAP = crate::Reg<sync_map::SYNC_MAP_SPEC>;
#[doc = "Sync map configure register"]
pub mod sync_map;
#[doc = "Sync address configure register\n\nRead-write, reset value `0`. Fields: [`R`](sync_addr::R), [`W`](sync_addr::W)."]
pub type SYNC_ADDR = crate::Reg<sync_addr::SYNC_ADDR_SPEC>;
#[doc = "Sync address configure register"]
pub mod sync_addr;
#[doc = "Sync size configure register\n\nRead-write, reset value `0`. Fields: [`R`](sync_size::R), [`W`](sync_size::W)."]
pub type SYNC_SIZE = crate::Reg<sync_size::SYNC_SIZE_SPEC>;
#[doc = "Sync size configure register"]
pub mod sync_size;
#[doc = "L1 instruction Cache 0 preload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_icache0_preload_ctrl::R), [`W`](l1_icache0_preload_ctrl::W)."]
pub type L1_ICACHE0_PRELOAD_CTRL =
    crate::Reg<l1_icache0_preload_ctrl::L1_ICACHE0_PRELOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 0 preload-operation control register"]
pub mod l1_icache0_preload_ctrl;
#[doc = "L1 instruction Cache 0 preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_preload_addr::R), [`W`](l1_icache0_preload_addr::W)."]
pub type L1_ICACHE0_PRELOAD_ADDR =
    crate::Reg<l1_icache0_preload_addr::L1_ICACHE0_PRELOAD_ADDR_SPEC>;
#[doc = "L1 instruction Cache 0 preload address configure register"]
pub mod l1_icache0_preload_addr;
#[doc = "L1 instruction Cache 0 preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_preload_size::R), [`W`](l1_icache0_preload_size::W)."]
pub type L1_ICACHE0_PRELOAD_SIZE =
    crate::Reg<l1_icache0_preload_size::L1_ICACHE0_PRELOAD_SIZE_SPEC>;
#[doc = "L1 instruction Cache 0 preload size configure register"]
pub mod l1_icache0_preload_size;
#[doc = "L1 instruction Cache 1 preload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_icache1_preload_ctrl::R), [`W`](l1_icache1_preload_ctrl::W)."]
pub type L1_ICACHE1_PRELOAD_CTRL =
    crate::Reg<l1_icache1_preload_ctrl::L1_ICACHE1_PRELOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 1 preload-operation control register"]
pub mod l1_icache1_preload_ctrl;
#[doc = "L1 instruction Cache 1 preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_preload_addr::R), [`W`](l1_icache1_preload_addr::W)."]
pub type L1_ICACHE1_PRELOAD_ADDR =
    crate::Reg<l1_icache1_preload_addr::L1_ICACHE1_PRELOAD_ADDR_SPEC>;
#[doc = "L1 instruction Cache 1 preload address configure register"]
pub mod l1_icache1_preload_addr;
#[doc = "L1 instruction Cache 1 preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_preload_size::R), [`W`](l1_icache1_preload_size::W)."]
pub type L1_ICACHE1_PRELOAD_SIZE =
    crate::Reg<l1_icache1_preload_size::L1_ICACHE1_PRELOAD_SIZE_SPEC>;
#[doc = "L1 instruction Cache 1 preload size configure register"]
pub mod l1_icache1_preload_size;
#[doc = "L1 instruction Cache 2 preload-operation control register\n\nRead-only, reset value `0x02`. Fields: [`R`](l1_icache2_preload_ctrl::R)."]
pub type L1_ICACHE2_PRELOAD_CTRL =
    crate::Reg<l1_icache2_preload_ctrl::L1_ICACHE2_PRELOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 2 preload-operation control register"]
pub mod l1_icache2_preload_ctrl;
#[doc = "L1 instruction Cache 2 preload address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_preload_addr::R)."]
pub type L1_ICACHE2_PRELOAD_ADDR =
    crate::Reg<l1_icache2_preload_addr::L1_ICACHE2_PRELOAD_ADDR_SPEC>;
#[doc = "L1 instruction Cache 2 preload address configure register"]
pub mod l1_icache2_preload_addr;
#[doc = "L1 instruction Cache 2 preload size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_preload_size::R)."]
pub type L1_ICACHE2_PRELOAD_SIZE =
    crate::Reg<l1_icache2_preload_size::L1_ICACHE2_PRELOAD_SIZE_SPEC>;
#[doc = "L1 instruction Cache 2 preload size configure register"]
pub mod l1_icache2_preload_size;
#[doc = "L1 instruction Cache 3 preload-operation control register\n\nRead-only, reset value `0x02`. Fields: [`R`](l1_icache3_preload_ctrl::R)."]
pub type L1_ICACHE3_PRELOAD_CTRL =
    crate::Reg<l1_icache3_preload_ctrl::L1_ICACHE3_PRELOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 3 preload-operation control register"]
pub mod l1_icache3_preload_ctrl;
#[doc = "L1 instruction Cache 3 preload address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_preload_addr::R)."]
pub type L1_ICACHE3_PRELOAD_ADDR =
    crate::Reg<l1_icache3_preload_addr::L1_ICACHE3_PRELOAD_ADDR_SPEC>;
#[doc = "L1 instruction Cache 3 preload address configure register"]
pub mod l1_icache3_preload_addr;
#[doc = "L1 instruction Cache 3 preload size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_preload_size::R)."]
pub type L1_ICACHE3_PRELOAD_SIZE =
    crate::Reg<l1_icache3_preload_size::L1_ICACHE3_PRELOAD_SIZE_SPEC>;
#[doc = "L1 instruction Cache 3 preload size configure register"]
pub mod l1_icache3_preload_size;
#[doc = "L1 data Cache preload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_dcache_preload_ctrl::R), [`W`](l1_dcache_preload_ctrl::W)."]
pub type L1_DCACHE_PRELOAD_CTRL = crate::Reg<l1_dcache_preload_ctrl::L1_DCACHE_PRELOAD_CTRL_SPEC>;
#[doc = "L1 data Cache preload-operation control register"]
pub mod l1_dcache_preload_ctrl;
#[doc = "L1 data Cache preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_preload_addr::R), [`W`](l1_dcache_preload_addr::W)."]
pub type L1_DCACHE_PRELOAD_ADDR = crate::Reg<l1_dcache_preload_addr::L1_DCACHE_PRELOAD_ADDR_SPEC>;
#[doc = "L1 data Cache preload address configure register"]
pub mod l1_dcache_preload_addr;
#[doc = "L1 data Cache preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_preload_size::R), [`W`](l1_dcache_preload_size::W)."]
pub type L1_DCACHE_PRELOAD_SIZE = crate::Reg<l1_dcache_preload_size::L1_DCACHE_PRELOAD_SIZE_SPEC>;
#[doc = "L1 data Cache preload size configure register"]
pub mod l1_dcache_preload_size;
#[doc = "L1 instruction Cache 0 autoload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_icache0_autoload_ctrl::R), [`W`](l1_icache0_autoload_ctrl::W)."]
pub type L1_ICACHE0_AUTOLOAD_CTRL =
    crate::Reg<l1_icache0_autoload_ctrl::L1_ICACHE0_AUTOLOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 0 autoload-operation control register"]
pub mod l1_icache0_autoload_ctrl;
#[doc = "L1 instruction Cache 0 autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_autoload_sct0_addr::R), [`W`](l1_icache0_autoload_sct0_addr::W)."]
pub type L1_ICACHE0_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l1_icache0_autoload_sct0_addr::L1_ICACHE0_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 0 autoload section 0 address configure register"]
pub mod l1_icache0_autoload_sct0_addr;
#[doc = "L1 instruction Cache 0 autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_autoload_sct0_size::R), [`W`](l1_icache0_autoload_sct0_size::W)."]
pub type L1_ICACHE0_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l1_icache0_autoload_sct0_size::L1_ICACHE0_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L1 instruction Cache 0 autoload section 0 size configure register"]
pub mod l1_icache0_autoload_sct0_size;
#[doc = "L1 instruction Cache 0 autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_autoload_sct1_addr::R), [`W`](l1_icache0_autoload_sct1_addr::W)."]
pub type L1_ICACHE0_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l1_icache0_autoload_sct1_addr::L1_ICACHE0_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 0 autoload section 1 address configure register"]
pub mod l1_icache0_autoload_sct1_addr;
#[doc = "L1 instruction Cache 0 autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache0_autoload_sct1_size::R), [`W`](l1_icache0_autoload_sct1_size::W)."]
pub type L1_ICACHE0_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l1_icache0_autoload_sct1_size::L1_ICACHE0_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L1 instruction Cache 0 autoload section 1 size configure register"]
pub mod l1_icache0_autoload_sct1_size;
#[doc = "L1 instruction Cache 1 autoload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_icache1_autoload_ctrl::R), [`W`](l1_icache1_autoload_ctrl::W)."]
pub type L1_ICACHE1_AUTOLOAD_CTRL =
    crate::Reg<l1_icache1_autoload_ctrl::L1_ICACHE1_AUTOLOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 1 autoload-operation control register"]
pub mod l1_icache1_autoload_ctrl;
#[doc = "L1 instruction Cache 1 autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_autoload_sct0_addr::R), [`W`](l1_icache1_autoload_sct0_addr::W)."]
pub type L1_ICACHE1_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l1_icache1_autoload_sct0_addr::L1_ICACHE1_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 1 autoload section 0 address configure register"]
pub mod l1_icache1_autoload_sct0_addr;
#[doc = "L1 instruction Cache 1 autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_autoload_sct0_size::R), [`W`](l1_icache1_autoload_sct0_size::W)."]
pub type L1_ICACHE1_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l1_icache1_autoload_sct0_size::L1_ICACHE1_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L1 instruction Cache 1 autoload section 0 size configure register"]
pub mod l1_icache1_autoload_sct0_size;
#[doc = "L1 instruction Cache 1 autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_autoload_sct1_addr::R), [`W`](l1_icache1_autoload_sct1_addr::W)."]
pub type L1_ICACHE1_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l1_icache1_autoload_sct1_addr::L1_ICACHE1_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 1 autoload section 1 address configure register"]
pub mod l1_icache1_autoload_sct1_addr;
#[doc = "L1 instruction Cache 1 autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_icache1_autoload_sct1_size::R), [`W`](l1_icache1_autoload_sct1_size::W)."]
pub type L1_ICACHE1_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l1_icache1_autoload_sct1_size::L1_ICACHE1_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L1 instruction Cache 1 autoload section 1 size configure register"]
pub mod l1_icache1_autoload_sct1_size;
#[doc = "L1 instruction Cache 2 autoload-operation control register\n\nRead-only, reset value `0x02`. Fields: [`R`](l1_icache2_autoload_ctrl::R)."]
pub type L1_ICACHE2_AUTOLOAD_CTRL =
    crate::Reg<l1_icache2_autoload_ctrl::L1_ICACHE2_AUTOLOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 2 autoload-operation control register"]
pub mod l1_icache2_autoload_ctrl;
#[doc = "L1 instruction Cache 2 autoload section 0 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_autoload_sct0_addr::R)."]
pub type L1_ICACHE2_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l1_icache2_autoload_sct0_addr::L1_ICACHE2_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 2 autoload section 0 address configure register"]
pub mod l1_icache2_autoload_sct0_addr;
#[doc = "L1 instruction Cache 2 autoload section 0 size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_autoload_sct0_size::R)."]
pub type L1_ICACHE2_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l1_icache2_autoload_sct0_size::L1_ICACHE2_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L1 instruction Cache 2 autoload section 0 size configure register"]
pub mod l1_icache2_autoload_sct0_size;
#[doc = "L1 instruction Cache 2 autoload section 1 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_autoload_sct1_addr::R)."]
pub type L1_ICACHE2_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l1_icache2_autoload_sct1_addr::L1_ICACHE2_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 2 autoload section 1 address configure register"]
pub mod l1_icache2_autoload_sct1_addr;
#[doc = "L1 instruction Cache 2 autoload section 1 size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_autoload_sct1_size::R)."]
pub type L1_ICACHE2_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l1_icache2_autoload_sct1_size::L1_ICACHE2_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L1 instruction Cache 2 autoload section 1 size configure register"]
pub mod l1_icache2_autoload_sct1_size;
#[doc = "L1 instruction Cache 3 autoload-operation control register\n\nRead-only, reset value `0x02`. Fields: [`R`](l1_icache3_autoload_ctrl::R)."]
pub type L1_ICACHE3_AUTOLOAD_CTRL =
    crate::Reg<l1_icache3_autoload_ctrl::L1_ICACHE3_AUTOLOAD_CTRL_SPEC>;
#[doc = "L1 instruction Cache 3 autoload-operation control register"]
pub mod l1_icache3_autoload_ctrl;
#[doc = "L1 instruction Cache 3 autoload section 0 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_autoload_sct0_addr::R)."]
pub type L1_ICACHE3_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l1_icache3_autoload_sct0_addr::L1_ICACHE3_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L1 instruction Cache 3 autoload section 0 address configure register"]
pub mod l1_icache3_autoload_sct0_addr;
#[doc = "L1 instruction Cache 3 autoload section 0 size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_autoload_sct0_size::R)."]
pub type L1_ICACHE3_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l1_icache3_autoload_sct0_size::L1_ICACHE3_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L1 instruction Cache 3 autoload section 0 size configure register"]
pub mod l1_icache3_autoload_sct0_size;
#[doc = "L1 instruction Cache 3 autoload section 1 address configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_autoload_sct1_addr::R)."]
pub type L1_ICACHE3_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l1_icache3_autoload_sct1_addr::L1_ICACHE3_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L1 instruction Cache 3 autoload section 1 address configure register"]
pub mod l1_icache3_autoload_sct1_addr;
#[doc = "L1 instruction Cache 3 autoload section 1 size configure register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_autoload_sct1_size::R)."]
pub type L1_ICACHE3_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l1_icache3_autoload_sct1_size::L1_ICACHE3_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L1 instruction Cache 3 autoload section 1 size configure register"]
pub mod l1_icache3_autoload_sct1_size;
#[doc = "L1 data Cache autoload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_dcache_autoload_ctrl::R), [`W`](l1_dcache_autoload_ctrl::W)."]
pub type L1_DCACHE_AUTOLOAD_CTRL =
    crate::Reg<l1_dcache_autoload_ctrl::L1_DCACHE_AUTOLOAD_CTRL_SPEC>;
#[doc = "L1 data Cache autoload-operation control register"]
pub mod l1_dcache_autoload_ctrl;
#[doc = "L1 data Cache autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct0_addr::R), [`W`](l1_dcache_autoload_sct0_addr::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l1_dcache_autoload_sct0_addr::L1_DCACHE_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L1 data Cache autoload section 0 address configure register"]
pub mod l1_dcache_autoload_sct0_addr;
#[doc = "L1 data Cache autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct0_size::R), [`W`](l1_dcache_autoload_sct0_size::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l1_dcache_autoload_sct0_size::L1_DCACHE_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L1 data Cache autoload section 0 size configure register"]
pub mod l1_dcache_autoload_sct0_size;
#[doc = "L1 data Cache autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct1_addr::R), [`W`](l1_dcache_autoload_sct1_addr::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l1_dcache_autoload_sct1_addr::L1_DCACHE_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L1 data Cache autoload section 1 address configure register"]
pub mod l1_dcache_autoload_sct1_addr;
#[doc = "L1 data Cache autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct1_size::R), [`W`](l1_dcache_autoload_sct1_size::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l1_dcache_autoload_sct1_size::L1_DCACHE_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L1 data Cache autoload section 1 size configure register"]
pub mod l1_dcache_autoload_sct1_size;
#[doc = "L1 data Cache autoload section 2 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct2_addr::R), [`W`](l1_dcache_autoload_sct2_addr::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT2_ADDR =
    crate::Reg<l1_dcache_autoload_sct2_addr::L1_DCACHE_AUTOLOAD_SCT2_ADDR_SPEC>;
#[doc = "L1 data Cache autoload section 2 address configure register"]
pub mod l1_dcache_autoload_sct2_addr;
#[doc = "L1 data Cache autoload section 2 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct2_size::R), [`W`](l1_dcache_autoload_sct2_size::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT2_SIZE =
    crate::Reg<l1_dcache_autoload_sct2_size::L1_DCACHE_AUTOLOAD_SCT2_SIZE_SPEC>;
#[doc = "L1 data Cache autoload section 2 size configure register"]
pub mod l1_dcache_autoload_sct2_size;
#[doc = "L1 data Cache autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct3_addr::R), [`W`](l1_dcache_autoload_sct3_addr::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT3_ADDR =
    crate::Reg<l1_dcache_autoload_sct3_addr::L1_DCACHE_AUTOLOAD_SCT3_ADDR_SPEC>;
#[doc = "L1 data Cache autoload section 1 address configure register"]
pub mod l1_dcache_autoload_sct3_addr;
#[doc = "L1 data Cache autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l1_dcache_autoload_sct3_size::R), [`W`](l1_dcache_autoload_sct3_size::W)."]
pub type L1_DCACHE_AUTOLOAD_SCT3_SIZE =
    crate::Reg<l1_dcache_autoload_sct3_size::L1_DCACHE_AUTOLOAD_SCT3_SIZE_SPEC>;
#[doc = "L1 data Cache autoload section 1 size configure register"]
pub mod l1_dcache_autoload_sct3_size;
#[doc = "Cache Access Counter Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_cnt_int_ena::R), [`W`](l1_cache_acs_cnt_int_ena::W)."]
pub type L1_CACHE_ACS_CNT_INT_ENA =
    crate::Reg<l1_cache_acs_cnt_int_ena::L1_CACHE_ACS_CNT_INT_ENA_SPEC>;
#[doc = "Cache Access Counter Interrupt enable register"]
pub mod l1_cache_acs_cnt_int_ena;
#[doc = "Cache Access Counter Interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_cnt_int_clr::R), [`W`](l1_cache_acs_cnt_int_clr::W)."]
pub type L1_CACHE_ACS_CNT_INT_CLR =
    crate::Reg<l1_cache_acs_cnt_int_clr::L1_CACHE_ACS_CNT_INT_CLR_SPEC>;
#[doc = "Cache Access Counter Interrupt clear register"]
pub mod l1_cache_acs_cnt_int_clr;
#[doc = "Cache Access Counter Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_cnt_int_raw::R), [`W`](l1_cache_acs_cnt_int_raw::W)."]
pub type L1_CACHE_ACS_CNT_INT_RAW =
    crate::Reg<l1_cache_acs_cnt_int_raw::L1_CACHE_ACS_CNT_INT_RAW_SPEC>;
#[doc = "Cache Access Counter Interrupt raw register"]
pub mod l1_cache_acs_cnt_int_raw;
#[doc = "Cache Access Counter Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](l1_cache_acs_cnt_int_st::R)."]
pub type L1_CACHE_ACS_CNT_INT_ST =
    crate::Reg<l1_cache_acs_cnt_int_st::L1_CACHE_ACS_CNT_INT_ST_SPEC>;
#[doc = "Cache Access Counter Interrupt status register"]
pub mod l1_cache_acs_cnt_int_st;
#[doc = "Cache Access Fail Configuration register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_fail_ctrl::R), [`W`](l1_cache_acs_fail_ctrl::W)."]
pub type L1_CACHE_ACS_FAIL_CTRL = crate::Reg<l1_cache_acs_fail_ctrl::L1_CACHE_ACS_FAIL_CTRL_SPEC>;
#[doc = "Cache Access Fail Configuration register"]
pub mod l1_cache_acs_fail_ctrl;
#[doc = "Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_fail_int_ena::R), [`W`](l1_cache_acs_fail_int_ena::W)."]
pub type L1_CACHE_ACS_FAIL_INT_ENA =
    crate::Reg<l1_cache_acs_fail_int_ena::L1_CACHE_ACS_FAIL_INT_ENA_SPEC>;
#[doc = "Cache Access Fail Interrupt enable register"]
pub mod l1_cache_acs_fail_int_ena;
#[doc = "L1-Cache Access Fail Interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_fail_int_clr::R), [`W`](l1_cache_acs_fail_int_clr::W)."]
pub type L1_CACHE_ACS_FAIL_INT_CLR =
    crate::Reg<l1_cache_acs_fail_int_clr::L1_CACHE_ACS_FAIL_INT_CLR_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt clear register"]
pub mod l1_cache_acs_fail_int_clr;
#[doc = "Cache Access Fail Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_fail_int_raw::R), [`W`](l1_cache_acs_fail_int_raw::W)."]
pub type L1_CACHE_ACS_FAIL_INT_RAW =
    crate::Reg<l1_cache_acs_fail_int_raw::L1_CACHE_ACS_FAIL_INT_RAW_SPEC>;
#[doc = "Cache Access Fail Interrupt raw register"]
pub mod l1_cache_acs_fail_int_raw;
#[doc = "Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](l1_cache_acs_fail_int_st::R)."]
pub type L1_CACHE_ACS_FAIL_INT_ST =
    crate::Reg<l1_cache_acs_fail_int_st::L1_CACHE_ACS_FAIL_INT_ST_SPEC>;
#[doc = "Cache Access Fail Interrupt status register"]
pub mod l1_cache_acs_fail_int_st;
#[doc = "Cache Access Counter enable and clear register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_acs_cnt_ctrl::R), [`W`](l1_cache_acs_cnt_ctrl::W)."]
pub type L1_CACHE_ACS_CNT_CTRL = crate::Reg<l1_cache_acs_cnt_ctrl::L1_CACHE_ACS_CNT_CTRL_SPEC>;
#[doc = "Cache Access Counter enable and clear register"]
pub mod l1_cache_acs_cnt_ctrl;
#[doc = "L1-ICache bus0 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus0_acs_hit_cnt::R)."]
pub type L1_IBUS0_ACS_HIT_CNT = crate::Reg<l1_ibus0_acs_hit_cnt::L1_IBUS0_ACS_HIT_CNT_SPEC>;
#[doc = "L1-ICache bus0 Hit-Access Counter register"]
pub mod l1_ibus0_acs_hit_cnt;
#[doc = "L1-ICache bus0 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus0_acs_miss_cnt::R)."]
pub type L1_IBUS0_ACS_MISS_CNT = crate::Reg<l1_ibus0_acs_miss_cnt::L1_IBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "L1-ICache bus0 Miss-Access Counter register"]
pub mod l1_ibus0_acs_miss_cnt;
#[doc = "L1-ICache bus0 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus0_acs_conflict_cnt::R)."]
pub type L1_IBUS0_ACS_CONFLICT_CNT =
    crate::Reg<l1_ibus0_acs_conflict_cnt::L1_IBUS0_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-ICache bus0 Conflict-Access Counter register"]
pub mod l1_ibus0_acs_conflict_cnt;
#[doc = "L1-ICache bus0 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus0_acs_nxtlvl_rd_cnt::R)."]
pub type L1_IBUS0_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_ibus0_acs_nxtlvl_rd_cnt::L1_IBUS0_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-ICache bus0 Next-Level-Access Counter register"]
pub mod l1_ibus0_acs_nxtlvl_rd_cnt;
#[doc = "L1-ICache bus1 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus1_acs_hit_cnt::R)."]
pub type L1_IBUS1_ACS_HIT_CNT = crate::Reg<l1_ibus1_acs_hit_cnt::L1_IBUS1_ACS_HIT_CNT_SPEC>;
#[doc = "L1-ICache bus1 Hit-Access Counter register"]
pub mod l1_ibus1_acs_hit_cnt;
#[doc = "L1-ICache bus1 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus1_acs_miss_cnt::R)."]
pub type L1_IBUS1_ACS_MISS_CNT = crate::Reg<l1_ibus1_acs_miss_cnt::L1_IBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "L1-ICache bus1 Miss-Access Counter register"]
pub mod l1_ibus1_acs_miss_cnt;
#[doc = "L1-ICache bus1 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus1_acs_conflict_cnt::R)."]
pub type L1_IBUS1_ACS_CONFLICT_CNT =
    crate::Reg<l1_ibus1_acs_conflict_cnt::L1_IBUS1_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-ICache bus1 Conflict-Access Counter register"]
pub mod l1_ibus1_acs_conflict_cnt;
#[doc = "L1-ICache bus1 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus1_acs_nxtlvl_rd_cnt::R)."]
pub type L1_IBUS1_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_ibus1_acs_nxtlvl_rd_cnt::L1_IBUS1_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-ICache bus1 Next-Level-Access Counter register"]
pub mod l1_ibus1_acs_nxtlvl_rd_cnt;
#[doc = "L1-ICache bus2 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus2_acs_hit_cnt::R)."]
pub type L1_IBUS2_ACS_HIT_CNT = crate::Reg<l1_ibus2_acs_hit_cnt::L1_IBUS2_ACS_HIT_CNT_SPEC>;
#[doc = "L1-ICache bus2 Hit-Access Counter register"]
pub mod l1_ibus2_acs_hit_cnt;
#[doc = "L1-ICache bus2 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus2_acs_miss_cnt::R)."]
pub type L1_IBUS2_ACS_MISS_CNT = crate::Reg<l1_ibus2_acs_miss_cnt::L1_IBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "L1-ICache bus2 Miss-Access Counter register"]
pub mod l1_ibus2_acs_miss_cnt;
#[doc = "L1-ICache bus2 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus2_acs_conflict_cnt::R)."]
pub type L1_IBUS2_ACS_CONFLICT_CNT =
    crate::Reg<l1_ibus2_acs_conflict_cnt::L1_IBUS2_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-ICache bus2 Conflict-Access Counter register"]
pub mod l1_ibus2_acs_conflict_cnt;
#[doc = "L1-ICache bus2 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus2_acs_nxtlvl_rd_cnt::R)."]
pub type L1_IBUS2_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_ibus2_acs_nxtlvl_rd_cnt::L1_IBUS2_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-ICache bus2 Next-Level-Access Counter register"]
pub mod l1_ibus2_acs_nxtlvl_rd_cnt;
#[doc = "L1-ICache bus3 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus3_acs_hit_cnt::R)."]
pub type L1_IBUS3_ACS_HIT_CNT = crate::Reg<l1_ibus3_acs_hit_cnt::L1_IBUS3_ACS_HIT_CNT_SPEC>;
#[doc = "L1-ICache bus3 Hit-Access Counter register"]
pub mod l1_ibus3_acs_hit_cnt;
#[doc = "L1-ICache bus3 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus3_acs_miss_cnt::R)."]
pub type L1_IBUS3_ACS_MISS_CNT = crate::Reg<l1_ibus3_acs_miss_cnt::L1_IBUS3_ACS_MISS_CNT_SPEC>;
#[doc = "L1-ICache bus3 Miss-Access Counter register"]
pub mod l1_ibus3_acs_miss_cnt;
#[doc = "L1-ICache bus3 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus3_acs_conflict_cnt::R)."]
pub type L1_IBUS3_ACS_CONFLICT_CNT =
    crate::Reg<l1_ibus3_acs_conflict_cnt::L1_IBUS3_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-ICache bus3 Conflict-Access Counter register"]
pub mod l1_ibus3_acs_conflict_cnt;
#[doc = "L1-ICache bus3 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_ibus3_acs_nxtlvl_rd_cnt::R)."]
pub type L1_IBUS3_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_ibus3_acs_nxtlvl_rd_cnt::L1_IBUS3_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-ICache bus3 Next-Level-Access Counter register"]
pub mod l1_ibus3_acs_nxtlvl_rd_cnt;
#[doc = "L1-DCache bus0 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus0_acs_hit_cnt::R)."]
pub type L1_DBUS0_ACS_HIT_CNT = crate::Reg<l1_dbus0_acs_hit_cnt::L1_DBUS0_ACS_HIT_CNT_SPEC>;
#[doc = "L1-DCache bus0 Hit-Access Counter register"]
pub mod l1_dbus0_acs_hit_cnt;
#[doc = "L1-DCache bus0 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus0_acs_miss_cnt::R)."]
pub type L1_DBUS0_ACS_MISS_CNT = crate::Reg<l1_dbus0_acs_miss_cnt::L1_DBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "L1-DCache bus0 Miss-Access Counter register"]
pub mod l1_dbus0_acs_miss_cnt;
#[doc = "L1-DCache bus0 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus0_acs_conflict_cnt::R)."]
pub type L1_DBUS0_ACS_CONFLICT_CNT =
    crate::Reg<l1_dbus0_acs_conflict_cnt::L1_DBUS0_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-DCache bus0 Conflict-Access Counter register"]
pub mod l1_dbus0_acs_conflict_cnt;
#[doc = "L1-DCache bus0 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus0_acs_nxtlvl_rd_cnt::R)."]
pub type L1_DBUS0_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_dbus0_acs_nxtlvl_rd_cnt::L1_DBUS0_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-DCache bus0 Next-Level-Access Counter register"]
pub mod l1_dbus0_acs_nxtlvl_rd_cnt;
#[doc = "L1-DCache bus0 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus0_acs_nxtlvl_wr_cnt::R)."]
pub type L1_DBUS0_ACS_NXTLVL_WR_CNT =
    crate::Reg<l1_dbus0_acs_nxtlvl_wr_cnt::L1_DBUS0_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L1-DCache bus0 WB-Access Counter register"]
pub mod l1_dbus0_acs_nxtlvl_wr_cnt;
#[doc = "L1-DCache bus1 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus1_acs_hit_cnt::R)."]
pub type L1_DBUS1_ACS_HIT_CNT = crate::Reg<l1_dbus1_acs_hit_cnt::L1_DBUS1_ACS_HIT_CNT_SPEC>;
#[doc = "L1-DCache bus1 Hit-Access Counter register"]
pub mod l1_dbus1_acs_hit_cnt;
#[doc = "L1-DCache bus1 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus1_acs_miss_cnt::R)."]
pub type L1_DBUS1_ACS_MISS_CNT = crate::Reg<l1_dbus1_acs_miss_cnt::L1_DBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "L1-DCache bus1 Miss-Access Counter register"]
pub mod l1_dbus1_acs_miss_cnt;
#[doc = "L1-DCache bus1 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus1_acs_conflict_cnt::R)."]
pub type L1_DBUS1_ACS_CONFLICT_CNT =
    crate::Reg<l1_dbus1_acs_conflict_cnt::L1_DBUS1_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-DCache bus1 Conflict-Access Counter register"]
pub mod l1_dbus1_acs_conflict_cnt;
#[doc = "L1-DCache bus1 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus1_acs_nxtlvl_rd_cnt::R)."]
pub type L1_DBUS1_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_dbus1_acs_nxtlvl_rd_cnt::L1_DBUS1_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-DCache bus1 Next-Level-Access Counter register"]
pub mod l1_dbus1_acs_nxtlvl_rd_cnt;
#[doc = "L1-DCache bus1 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus1_acs_nxtlvl_wr_cnt::R)."]
pub type L1_DBUS1_ACS_NXTLVL_WR_CNT =
    crate::Reg<l1_dbus1_acs_nxtlvl_wr_cnt::L1_DBUS1_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L1-DCache bus1 WB-Access Counter register"]
pub mod l1_dbus1_acs_nxtlvl_wr_cnt;
#[doc = "L1-DCache bus2 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus2_acs_hit_cnt::R)."]
pub type L1_DBUS2_ACS_HIT_CNT = crate::Reg<l1_dbus2_acs_hit_cnt::L1_DBUS2_ACS_HIT_CNT_SPEC>;
#[doc = "L1-DCache bus2 Hit-Access Counter register"]
pub mod l1_dbus2_acs_hit_cnt;
#[doc = "L1-DCache bus2 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus2_acs_miss_cnt::R)."]
pub type L1_DBUS2_ACS_MISS_CNT = crate::Reg<l1_dbus2_acs_miss_cnt::L1_DBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "L1-DCache bus2 Miss-Access Counter register"]
pub mod l1_dbus2_acs_miss_cnt;
#[doc = "L1-DCache bus2 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus2_acs_conflict_cnt::R)."]
pub type L1_DBUS2_ACS_CONFLICT_CNT =
    crate::Reg<l1_dbus2_acs_conflict_cnt::L1_DBUS2_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-DCache bus2 Conflict-Access Counter register"]
pub mod l1_dbus2_acs_conflict_cnt;
#[doc = "L1-DCache bus2 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus2_acs_nxtlvl_rd_cnt::R)."]
pub type L1_DBUS2_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_dbus2_acs_nxtlvl_rd_cnt::L1_DBUS2_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-DCache bus2 Next-Level-Access Counter register"]
pub mod l1_dbus2_acs_nxtlvl_rd_cnt;
#[doc = "L1-DCache bus2 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus2_acs_nxtlvl_wr_cnt::R)."]
pub type L1_DBUS2_ACS_NXTLVL_WR_CNT =
    crate::Reg<l1_dbus2_acs_nxtlvl_wr_cnt::L1_DBUS2_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L1-DCache bus2 WB-Access Counter register"]
pub mod l1_dbus2_acs_nxtlvl_wr_cnt;
#[doc = "L1-DCache bus3 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus3_acs_hit_cnt::R)."]
pub type L1_DBUS3_ACS_HIT_CNT = crate::Reg<l1_dbus3_acs_hit_cnt::L1_DBUS3_ACS_HIT_CNT_SPEC>;
#[doc = "L1-DCache bus3 Hit-Access Counter register"]
pub mod l1_dbus3_acs_hit_cnt;
#[doc = "L1-DCache bus3 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus3_acs_miss_cnt::R)."]
pub type L1_DBUS3_ACS_MISS_CNT = crate::Reg<l1_dbus3_acs_miss_cnt::L1_DBUS3_ACS_MISS_CNT_SPEC>;
#[doc = "L1-DCache bus3 Miss-Access Counter register"]
pub mod l1_dbus3_acs_miss_cnt;
#[doc = "L1-DCache bus3 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus3_acs_conflict_cnt::R)."]
pub type L1_DBUS3_ACS_CONFLICT_CNT =
    crate::Reg<l1_dbus3_acs_conflict_cnt::L1_DBUS3_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L1-DCache bus3 Conflict-Access Counter register"]
pub mod l1_dbus3_acs_conflict_cnt;
#[doc = "L1-DCache bus3 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus3_acs_nxtlvl_rd_cnt::R)."]
pub type L1_DBUS3_ACS_NXTLVL_RD_CNT =
    crate::Reg<l1_dbus3_acs_nxtlvl_rd_cnt::L1_DBUS3_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L1-DCache bus3 Next-Level-Access Counter register"]
pub mod l1_dbus3_acs_nxtlvl_rd_cnt;
#[doc = "L1-DCache bus3 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dbus3_acs_nxtlvl_wr_cnt::R)."]
pub type L1_DBUS3_ACS_NXTLVL_WR_CNT =
    crate::Reg<l1_dbus3_acs_nxtlvl_wr_cnt::L1_DBUS3_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L1-DCache bus3 WB-Access Counter register"]
pub mod l1_dbus3_acs_nxtlvl_wr_cnt;
#[doc = "L1-ICache0 Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache0_acs_fail_id_attr::R)."]
pub type L1_ICACHE0_ACS_FAIL_ID_ATTR =
    crate::Reg<l1_icache0_acs_fail_id_attr::L1_ICACHE0_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L1-ICache0 Access Fail ID/attribution information register"]
pub mod l1_icache0_acs_fail_id_attr;
#[doc = "L1-ICache0 Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache0_acs_fail_addr::R)."]
pub type L1_ICACHE0_ACS_FAIL_ADDR =
    crate::Reg<l1_icache0_acs_fail_addr::L1_ICACHE0_ACS_FAIL_ADDR_SPEC>;
#[doc = "L1-ICache0 Access Fail Address information register"]
pub mod l1_icache0_acs_fail_addr;
#[doc = "L1-ICache0 Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache1_acs_fail_id_attr::R)."]
pub type L1_ICACHE1_ACS_FAIL_ID_ATTR =
    crate::Reg<l1_icache1_acs_fail_id_attr::L1_ICACHE1_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L1-ICache0 Access Fail ID/attribution information register"]
pub mod l1_icache1_acs_fail_id_attr;
#[doc = "L1-ICache0 Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache1_acs_fail_addr::R)."]
pub type L1_ICACHE1_ACS_FAIL_ADDR =
    crate::Reg<l1_icache1_acs_fail_addr::L1_ICACHE1_ACS_FAIL_ADDR_SPEC>;
#[doc = "L1-ICache0 Access Fail Address information register"]
pub mod l1_icache1_acs_fail_addr;
#[doc = "L1-ICache0 Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_acs_fail_id_attr::R)."]
pub type L1_ICACHE2_ACS_FAIL_ID_ATTR =
    crate::Reg<l1_icache2_acs_fail_id_attr::L1_ICACHE2_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L1-ICache0 Access Fail ID/attribution information register"]
pub mod l1_icache2_acs_fail_id_attr;
#[doc = "L1-ICache0 Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache2_acs_fail_addr::R)."]
pub type L1_ICACHE2_ACS_FAIL_ADDR =
    crate::Reg<l1_icache2_acs_fail_addr::L1_ICACHE2_ACS_FAIL_ADDR_SPEC>;
#[doc = "L1-ICache0 Access Fail Address information register"]
pub mod l1_icache2_acs_fail_addr;
#[doc = "L1-ICache0 Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_acs_fail_id_attr::R)."]
pub type L1_ICACHE3_ACS_FAIL_ID_ATTR =
    crate::Reg<l1_icache3_acs_fail_id_attr::L1_ICACHE3_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L1-ICache0 Access Fail ID/attribution information register"]
pub mod l1_icache3_acs_fail_id_attr;
#[doc = "L1-ICache0 Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_icache3_acs_fail_addr::R)."]
pub type L1_ICACHE3_ACS_FAIL_ADDR =
    crate::Reg<l1_icache3_acs_fail_addr::L1_ICACHE3_ACS_FAIL_ADDR_SPEC>;
#[doc = "L1-ICache0 Access Fail Address information register"]
pub mod l1_icache3_acs_fail_addr;
#[doc = "L1-DCache Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dcache_acs_fail_id_attr::R)."]
pub type L1_DCACHE_ACS_FAIL_ID_ATTR =
    crate::Reg<l1_dcache_acs_fail_id_attr::L1_DCACHE_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L1-DCache Access Fail ID/attribution information register"]
pub mod l1_dcache_acs_fail_id_attr;
#[doc = "L1-DCache Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l1_dcache_acs_fail_addr::R)."]
pub type L1_DCACHE_ACS_FAIL_ADDR =
    crate::Reg<l1_dcache_acs_fail_addr::L1_DCACHE_ACS_FAIL_ADDR_SPEC>;
#[doc = "L1-DCache Access Fail Address information register"]
pub mod l1_dcache_acs_fail_addr;
#[doc = "L1-Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](sync_l1_cache_preload_int_ena::R), [`W`](sync_l1_cache_preload_int_ena::W)."]
pub type SYNC_L1_CACHE_PRELOAD_INT_ENA =
    crate::Reg<sync_l1_cache_preload_int_ena::SYNC_L1_CACHE_PRELOAD_INT_ENA_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt enable register"]
pub mod sync_l1_cache_preload_int_ena;
#[doc = "Sync Preload operation Interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](sync_l1_cache_preload_int_clr::R), [`W`](sync_l1_cache_preload_int_clr::W)."]
pub type SYNC_L1_CACHE_PRELOAD_INT_CLR =
    crate::Reg<sync_l1_cache_preload_int_clr::SYNC_L1_CACHE_PRELOAD_INT_CLR_SPEC>;
#[doc = "Sync Preload operation Interrupt clear register"]
pub mod sync_l1_cache_preload_int_clr;
#[doc = "Sync Preload operation Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](sync_l1_cache_preload_int_raw::R), [`W`](sync_l1_cache_preload_int_raw::W)."]
pub type SYNC_L1_CACHE_PRELOAD_INT_RAW =
    crate::Reg<sync_l1_cache_preload_int_raw::SYNC_L1_CACHE_PRELOAD_INT_RAW_SPEC>;
#[doc = "Sync Preload operation Interrupt raw register"]
pub mod sync_l1_cache_preload_int_raw;
#[doc = "L1-Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](sync_l1_cache_preload_int_st::R)."]
pub type SYNC_L1_CACHE_PRELOAD_INT_ST =
    crate::Reg<sync_l1_cache_preload_int_st::SYNC_L1_CACHE_PRELOAD_INT_ST_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt status register"]
pub mod sync_l1_cache_preload_int_st;
#[doc = "Cache Sync/Preload Operation exception register\n\nRead-only, reset value `0`. Fields: [`R`](sync_l1_cache_preload_exception::R)."]
pub type SYNC_L1_CACHE_PRELOAD_EXCEPTION =
    crate::Reg<sync_l1_cache_preload_exception::SYNC_L1_CACHE_PRELOAD_EXCEPTION_SPEC>;
#[doc = "Cache Sync/Preload Operation exception register"]
pub mod sync_l1_cache_preload_exception;
#[doc = "Cache Sync Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_sync_rst_ctrl::R), [`W`](l1_cache_sync_rst_ctrl::W)."]
pub type L1_CACHE_SYNC_RST_CTRL = crate::Reg<l1_cache_sync_rst_ctrl::L1_CACHE_SYNC_RST_CTRL_SPEC>;
#[doc = "Cache Sync Reset control register"]
pub mod l1_cache_sync_rst_ctrl;
#[doc = "Cache Preload Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_preload_rst_ctrl::R), [`W`](l1_cache_preload_rst_ctrl::W)."]
pub type L1_CACHE_PRELOAD_RST_CTRL =
    crate::Reg<l1_cache_preload_rst_ctrl::L1_CACHE_PRELOAD_RST_CTRL_SPEC>;
#[doc = "Cache Preload Reset control register"]
pub mod l1_cache_preload_rst_ctrl;
#[doc = "Cache Autoload buffer clear control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_autoload_buf_clr_ctrl::R), [`W`](l1_cache_autoload_buf_clr_ctrl::W)."]
pub type L1_CACHE_AUTOLOAD_BUF_CLR_CTRL =
    crate::Reg<l1_cache_autoload_buf_clr_ctrl::L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>;
#[doc = "Cache Autoload buffer clear control register"]
pub mod l1_cache_autoload_buf_clr_ctrl;
#[doc = "Unallocate request buffer clear registers\n\nRead-write, reset value `0`. Fields: [`R`](l1_unallocate_buffer_clear::R), [`W`](l1_unallocate_buffer_clear::W)."]
pub type L1_UNALLOCATE_BUFFER_CLEAR =
    crate::Reg<l1_unallocate_buffer_clear::L1_UNALLOCATE_BUFFER_CLEAR_SPEC>;
#[doc = "Unallocate request buffer clear registers"]
pub mod l1_unallocate_buffer_clear;
#[doc = "Cache Tag and Data memory Object control register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_object_ctrl::R), [`W`](l1_cache_object_ctrl::W)."]
pub type L1_CACHE_OBJECT_CTRL = crate::Reg<l1_cache_object_ctrl::L1_CACHE_OBJECT_CTRL_SPEC>;
#[doc = "Cache Tag and Data memory Object control register"]
pub mod l1_cache_object_ctrl;
#[doc = "Cache Tag and Data memory way register\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_way_object::R), [`W`](l1_cache_way_object::W)."]
pub type L1_CACHE_WAY_OBJECT = crate::Reg<l1_cache_way_object::L1_CACHE_WAY_OBJECT_SPEC>;
#[doc = "Cache Tag and Data memory way register"]
pub mod l1_cache_way_object;
#[doc = "Cache Vaddr register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](l1_cache_vaddr::R), [`W`](l1_cache_vaddr::W)."]
pub type L1_CACHE_VADDR = crate::Reg<l1_cache_vaddr::L1_CACHE_VADDR_SPEC>;
#[doc = "Cache Vaddr register"]
pub mod l1_cache_vaddr;
#[doc = "Cache Tag/data memory content register\n\nRead-write, reset value `0x0268`. Fields: [`R`](l1_cache_debug_bus::R), [`W`](l1_cache_debug_bus::W)."]
pub type L1_CACHE_DEBUG_BUS = crate::Reg<l1_cache_debug_bus::L1_CACHE_DEBUG_BUS_SPEC>;
#[doc = "Cache Tag/data memory content register"]
pub mod l1_cache_debug_bus;
#[doc = "USED TO SPLIT L1 CACHE AND L2 CACHE\n\nRead-only, reset value `0x026c`. Fields: [`R`](level_split0::R)."]
pub type LEVEL_SPLIT0 = crate::Reg<level_split0::LEVEL_SPLIT0_SPEC>;
#[doc = "USED TO SPLIT L1 CACHE AND L2 CACHE"]
pub mod level_split0;
#[doc = "L2 Cache(L2-Cache) control register\n\nRead-write, reset value `0x10`. Fields: [`R`](l2_cache_ctrl::R), [`W`](l2_cache_ctrl::W)."]
pub type L2_CACHE_CTRL = crate::Reg<l2_cache_ctrl::L2_CACHE_CTRL_SPEC>;
#[doc = "L2 Cache(L2-Cache) control register"]
pub mod l2_cache_ctrl;
#[doc = "Bypass Cache configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_bypass_cache_conf::R), [`W`](l2_bypass_cache_conf::W)."]
pub type L2_BYPASS_CACHE_CONF = crate::Reg<l2_bypass_cache_conf::L2_BYPASS_CACHE_CONF_SPEC>;
#[doc = "Bypass Cache configure register"]
pub mod l2_bypass_cache_conf;
#[doc = "L2 Cache CacheSize mode configure register\n\nRead-write, reset value `0x0200`. Fields: [`R`](l2_cache_cachesize_conf::R), [`W`](l2_cache_cachesize_conf::W)."]
pub type L2_CACHE_CACHESIZE_CONF =
    crate::Reg<l2_cache_cachesize_conf::L2_CACHE_CACHESIZE_CONF_SPEC>;
#[doc = "L2 Cache CacheSize mode configure register"]
pub mod l2_cache_cachesize_conf;
#[doc = "L2 Cache BlockSize mode configure register\n\nRead-write, reset value `0x08`. Fields: [`R`](l2_cache_blocksize_conf::R), [`W`](l2_cache_blocksize_conf::W)."]
pub type L2_CACHE_BLOCKSIZE_CONF =
    crate::Reg<l2_cache_blocksize_conf::L2_CACHE_BLOCKSIZE_CONF_SPEC>;
#[doc = "L2 Cache BlockSize mode configure register"]
pub mod l2_cache_blocksize_conf;
#[doc = "Cache wrap around control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_wrap_around_ctrl::R), [`W`](l2_cache_wrap_around_ctrl::W)."]
pub type L2_CACHE_WRAP_AROUND_CTRL =
    crate::Reg<l2_cache_wrap_around_ctrl::L2_CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "Cache wrap around control register"]
pub mod l2_cache_wrap_around_ctrl;
#[doc = "Cache tag memory power control register\n\nRead-write, reset value `0x0050_0000`. Fields: [`R`](l2_cache_tag_mem_power_ctrl::R), [`W`](l2_cache_tag_mem_power_ctrl::W)."]
pub type L2_CACHE_TAG_MEM_POWER_CTRL =
    crate::Reg<l2_cache_tag_mem_power_ctrl::L2_CACHE_TAG_MEM_POWER_CTRL_SPEC>;
#[doc = "Cache tag memory power control register"]
pub mod l2_cache_tag_mem_power_ctrl;
#[doc = "Cache data memory power control register\n\nRead-write, reset value `0x0050_0000`. Fields: [`R`](l2_cache_data_mem_power_ctrl::R), [`W`](l2_cache_data_mem_power_ctrl::W)."]
pub type L2_CACHE_DATA_MEM_POWER_CTRL =
    crate::Reg<l2_cache_data_mem_power_ctrl::L2_CACHE_DATA_MEM_POWER_CTRL_SPEC>;
#[doc = "Cache data memory power control register"]
pub mod l2_cache_data_mem_power_ctrl;
#[doc = "Cache Freeze control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_freeze_ctrl::R), [`W`](l2_cache_freeze_ctrl::W)."]
pub type L2_CACHE_FREEZE_CTRL = crate::Reg<l2_cache_freeze_ctrl::L2_CACHE_FREEZE_CTRL_SPEC>;
#[doc = "Cache Freeze control register"]
pub mod l2_cache_freeze_ctrl;
#[doc = "Cache data memory access configure register\n\nRead-write, reset value `0x0030_0000`. Fields: [`R`](l2_cache_data_mem_acs_conf::R), [`W`](l2_cache_data_mem_acs_conf::W)."]
pub type L2_CACHE_DATA_MEM_ACS_CONF =
    crate::Reg<l2_cache_data_mem_acs_conf::L2_CACHE_DATA_MEM_ACS_CONF_SPEC>;
#[doc = "Cache data memory access configure register"]
pub mod l2_cache_data_mem_acs_conf;
#[doc = "Cache tag memory access configure register\n\nRead-write, reset value `0x0030_0000`. Fields: [`R`](l2_cache_tag_mem_acs_conf::R), [`W`](l2_cache_tag_mem_acs_conf::W)."]
pub type L2_CACHE_TAG_MEM_ACS_CONF =
    crate::Reg<l2_cache_tag_mem_acs_conf::L2_CACHE_TAG_MEM_ACS_CONF_SPEC>;
#[doc = "Cache tag memory access configure register"]
pub mod l2_cache_tag_mem_acs_conf;
#[doc = "L2 Cache prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_prelock_conf::R), [`W`](l2_cache_prelock_conf::W)."]
pub type L2_CACHE_PRELOCK_CONF = crate::Reg<l2_cache_prelock_conf::L2_CACHE_PRELOCK_CONF_SPEC>;
#[doc = "L2 Cache prelock configure register"]
pub mod l2_cache_prelock_conf;
#[doc = "L2 Cache prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_prelock_sct0_addr::R), [`W`](l2_cache_prelock_sct0_addr::W)."]
pub type L2_CACHE_PRELOCK_SCT0_ADDR =
    crate::Reg<l2_cache_prelock_sct0_addr::L2_CACHE_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "L2 Cache prelock section0 address configure register"]
pub mod l2_cache_prelock_sct0_addr;
#[doc = "L2 Cache prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_prelock_sct1_addr::R), [`W`](l2_cache_prelock_sct1_addr::W)."]
pub type L2_CACHE_PRELOCK_SCT1_ADDR =
    crate::Reg<l2_cache_prelock_sct1_addr::L2_CACHE_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "L2 Cache prelock section1 address configure register"]
pub mod l2_cache_prelock_sct1_addr;
#[doc = "L2 Cache prelock section size configure register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](l2_cache_prelock_sct_size::R), [`W`](l2_cache_prelock_sct_size::W)."]
pub type L2_CACHE_PRELOCK_SCT_SIZE =
    crate::Reg<l2_cache_prelock_sct_size::L2_CACHE_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "L2 Cache prelock section size configure register"]
pub mod l2_cache_prelock_sct_size;
#[doc = "L2 Cache preload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l2_cache_preload_ctrl::R), [`W`](l2_cache_preload_ctrl::W)."]
pub type L2_CACHE_PRELOAD_CTRL = crate::Reg<l2_cache_preload_ctrl::L2_CACHE_PRELOAD_CTRL_SPEC>;
#[doc = "L2 Cache preload-operation control register"]
pub mod l2_cache_preload_ctrl;
#[doc = "L2 Cache preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_preload_addr::R), [`W`](l2_cache_preload_addr::W)."]
pub type L2_CACHE_PRELOAD_ADDR = crate::Reg<l2_cache_preload_addr::L2_CACHE_PRELOAD_ADDR_SPEC>;
#[doc = "L2 Cache preload address configure register"]
pub mod l2_cache_preload_addr;
#[doc = "L2 Cache preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_preload_size::R), [`W`](l2_cache_preload_size::W)."]
pub type L2_CACHE_PRELOAD_SIZE = crate::Reg<l2_cache_preload_size::L2_CACHE_PRELOAD_SIZE_SPEC>;
#[doc = "L2 Cache preload size configure register"]
pub mod l2_cache_preload_size;
#[doc = "L2 Cache autoload-operation control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l2_cache_autoload_ctrl::R), [`W`](l2_cache_autoload_ctrl::W)."]
pub type L2_CACHE_AUTOLOAD_CTRL = crate::Reg<l2_cache_autoload_ctrl::L2_CACHE_AUTOLOAD_CTRL_SPEC>;
#[doc = "L2 Cache autoload-operation control register"]
pub mod l2_cache_autoload_ctrl;
#[doc = "L2 Cache autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct0_addr::R), [`W`](l2_cache_autoload_sct0_addr::W)."]
pub type L2_CACHE_AUTOLOAD_SCT0_ADDR =
    crate::Reg<l2_cache_autoload_sct0_addr::L2_CACHE_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "L2 Cache autoload section 0 address configure register"]
pub mod l2_cache_autoload_sct0_addr;
#[doc = "L2 Cache autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct0_size::R), [`W`](l2_cache_autoload_sct0_size::W)."]
pub type L2_CACHE_AUTOLOAD_SCT0_SIZE =
    crate::Reg<l2_cache_autoload_sct0_size::L2_CACHE_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "L2 Cache autoload section 0 size configure register"]
pub mod l2_cache_autoload_sct0_size;
#[doc = "L2 Cache autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct1_addr::R), [`W`](l2_cache_autoload_sct1_addr::W)."]
pub type L2_CACHE_AUTOLOAD_SCT1_ADDR =
    crate::Reg<l2_cache_autoload_sct1_addr::L2_CACHE_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "L2 Cache autoload section 1 address configure register"]
pub mod l2_cache_autoload_sct1_addr;
#[doc = "L2 Cache autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct1_size::R), [`W`](l2_cache_autoload_sct1_size::W)."]
pub type L2_CACHE_AUTOLOAD_SCT1_SIZE =
    crate::Reg<l2_cache_autoload_sct1_size::L2_CACHE_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "L2 Cache autoload section 1 size configure register"]
pub mod l2_cache_autoload_sct1_size;
#[doc = "L2 Cache autoload section 2 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct2_addr::R), [`W`](l2_cache_autoload_sct2_addr::W)."]
pub type L2_CACHE_AUTOLOAD_SCT2_ADDR =
    crate::Reg<l2_cache_autoload_sct2_addr::L2_CACHE_AUTOLOAD_SCT2_ADDR_SPEC>;
#[doc = "L2 Cache autoload section 2 address configure register"]
pub mod l2_cache_autoload_sct2_addr;
#[doc = "L2 Cache autoload section 2 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct2_size::R), [`W`](l2_cache_autoload_sct2_size::W)."]
pub type L2_CACHE_AUTOLOAD_SCT2_SIZE =
    crate::Reg<l2_cache_autoload_sct2_size::L2_CACHE_AUTOLOAD_SCT2_SIZE_SPEC>;
#[doc = "L2 Cache autoload section 2 size configure register"]
pub mod l2_cache_autoload_sct2_size;
#[doc = "L2 Cache autoload section 3 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct3_addr::R), [`W`](l2_cache_autoload_sct3_addr::W)."]
pub type L2_CACHE_AUTOLOAD_SCT3_ADDR =
    crate::Reg<l2_cache_autoload_sct3_addr::L2_CACHE_AUTOLOAD_SCT3_ADDR_SPEC>;
#[doc = "L2 Cache autoload section 3 address configure register"]
pub mod l2_cache_autoload_sct3_addr;
#[doc = "L2 Cache autoload section 3 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_sct3_size::R), [`W`](l2_cache_autoload_sct3_size::W)."]
pub type L2_CACHE_AUTOLOAD_SCT3_SIZE =
    crate::Reg<l2_cache_autoload_sct3_size::L2_CACHE_AUTOLOAD_SCT3_SIZE_SPEC>;
#[doc = "L2 Cache autoload section 3 size configure register"]
pub mod l2_cache_autoload_sct3_size;
#[doc = "Cache Access Counter Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_cnt_int_ena::R), [`W`](l2_cache_acs_cnt_int_ena::W)."]
pub type L2_CACHE_ACS_CNT_INT_ENA =
    crate::Reg<l2_cache_acs_cnt_int_ena::L2_CACHE_ACS_CNT_INT_ENA_SPEC>;
#[doc = "Cache Access Counter Interrupt enable register"]
pub mod l2_cache_acs_cnt_int_ena;
#[doc = "Cache Access Counter Interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_cnt_int_clr::R), [`W`](l2_cache_acs_cnt_int_clr::W)."]
pub type L2_CACHE_ACS_CNT_INT_CLR =
    crate::Reg<l2_cache_acs_cnt_int_clr::L2_CACHE_ACS_CNT_INT_CLR_SPEC>;
#[doc = "Cache Access Counter Interrupt clear register"]
pub mod l2_cache_acs_cnt_int_clr;
#[doc = "Cache Access Counter Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_cnt_int_raw::R), [`W`](l2_cache_acs_cnt_int_raw::W)."]
pub type L2_CACHE_ACS_CNT_INT_RAW =
    crate::Reg<l2_cache_acs_cnt_int_raw::L2_CACHE_ACS_CNT_INT_RAW_SPEC>;
#[doc = "Cache Access Counter Interrupt raw register"]
pub mod l2_cache_acs_cnt_int_raw;
#[doc = "Cache Access Counter Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_acs_cnt_int_st::R)."]
pub type L2_CACHE_ACS_CNT_INT_ST =
    crate::Reg<l2_cache_acs_cnt_int_st::L2_CACHE_ACS_CNT_INT_ST_SPEC>;
#[doc = "Cache Access Counter Interrupt status register"]
pub mod l2_cache_acs_cnt_int_st;
#[doc = "Cache Access Fail Configuration register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_fail_ctrl::R), [`W`](l2_cache_acs_fail_ctrl::W)."]
pub type L2_CACHE_ACS_FAIL_CTRL = crate::Reg<l2_cache_acs_fail_ctrl::L2_CACHE_ACS_FAIL_CTRL_SPEC>;
#[doc = "Cache Access Fail Configuration register"]
pub mod l2_cache_acs_fail_ctrl;
#[doc = "Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_fail_int_ena::R), [`W`](l2_cache_acs_fail_int_ena::W)."]
pub type L2_CACHE_ACS_FAIL_INT_ENA =
    crate::Reg<l2_cache_acs_fail_int_ena::L2_CACHE_ACS_FAIL_INT_ENA_SPEC>;
#[doc = "Cache Access Fail Interrupt enable register"]
pub mod l2_cache_acs_fail_int_ena;
#[doc = "L1-Cache Access Fail Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](l2_cache_acs_fail_int_clr::W)."]
pub type L2_CACHE_ACS_FAIL_INT_CLR =
    crate::Reg<l2_cache_acs_fail_int_clr::L2_CACHE_ACS_FAIL_INT_CLR_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt clear register"]
pub mod l2_cache_acs_fail_int_clr;
#[doc = "Cache Access Fail Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_fail_int_raw::R), [`W`](l2_cache_acs_fail_int_raw::W)."]
pub type L2_CACHE_ACS_FAIL_INT_RAW =
    crate::Reg<l2_cache_acs_fail_int_raw::L2_CACHE_ACS_FAIL_INT_RAW_SPEC>;
#[doc = "Cache Access Fail Interrupt raw register"]
pub mod l2_cache_acs_fail_int_raw;
#[doc = "Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_acs_fail_int_st::R)."]
pub type L2_CACHE_ACS_FAIL_INT_ST =
    crate::Reg<l2_cache_acs_fail_int_st::L2_CACHE_ACS_FAIL_INT_ST_SPEC>;
#[doc = "Cache Access Fail Interrupt status register"]
pub mod l2_cache_acs_fail_int_st;
#[doc = "Cache Access Counter enable and clear register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_acs_cnt_ctrl::R), [`W`](l2_cache_acs_cnt_ctrl::W)."]
pub type L2_CACHE_ACS_CNT_CTRL = crate::Reg<l2_cache_acs_cnt_ctrl::L2_CACHE_ACS_CNT_CTRL_SPEC>;
#[doc = "Cache Access Counter enable and clear register"]
pub mod l2_cache_acs_cnt_ctrl;
#[doc = "L2-Cache bus0 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus0_acs_hit_cnt::R)."]
pub type L2_IBUS0_ACS_HIT_CNT = crate::Reg<l2_ibus0_acs_hit_cnt::L2_IBUS0_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus0 Hit-Access Counter register"]
pub mod l2_ibus0_acs_hit_cnt;
#[doc = "L2-Cache bus0 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus0_acs_miss_cnt::R)."]
pub type L2_IBUS0_ACS_MISS_CNT = crate::Reg<l2_ibus0_acs_miss_cnt::L2_IBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus0 Miss-Access Counter register"]
pub mod l2_ibus0_acs_miss_cnt;
#[doc = "L2-Cache bus0 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus0_acs_conflict_cnt::R)."]
pub type L2_IBUS0_ACS_CONFLICT_CNT =
    crate::Reg<l2_ibus0_acs_conflict_cnt::L2_IBUS0_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus0 Conflict-Access Counter register"]
pub mod l2_ibus0_acs_conflict_cnt;
#[doc = "L2-Cache bus0 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus0_acs_nxtlvl_rd_cnt::R)."]
pub type L2_IBUS0_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_ibus0_acs_nxtlvl_rd_cnt::L2_IBUS0_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus0 Next-Level-Access Counter register"]
pub mod l2_ibus0_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus1 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus1_acs_hit_cnt::R)."]
pub type L2_IBUS1_ACS_HIT_CNT = crate::Reg<l2_ibus1_acs_hit_cnt::L2_IBUS1_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus1 Hit-Access Counter register"]
pub mod l2_ibus1_acs_hit_cnt;
#[doc = "L2-Cache bus1 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus1_acs_miss_cnt::R)."]
pub type L2_IBUS1_ACS_MISS_CNT = crate::Reg<l2_ibus1_acs_miss_cnt::L2_IBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus1 Miss-Access Counter register"]
pub mod l2_ibus1_acs_miss_cnt;
#[doc = "L2-Cache bus1 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus1_acs_conflict_cnt::R)."]
pub type L2_IBUS1_ACS_CONFLICT_CNT =
    crate::Reg<l2_ibus1_acs_conflict_cnt::L2_IBUS1_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus1 Conflict-Access Counter register"]
pub mod l2_ibus1_acs_conflict_cnt;
#[doc = "L2-Cache bus1 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus1_acs_nxtlvl_rd_cnt::R)."]
pub type L2_IBUS1_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_ibus1_acs_nxtlvl_rd_cnt::L2_IBUS1_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus1 Next-Level-Access Counter register"]
pub mod l2_ibus1_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus2 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus2_acs_hit_cnt::R)."]
pub type L2_IBUS2_ACS_HIT_CNT = crate::Reg<l2_ibus2_acs_hit_cnt::L2_IBUS2_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus2 Hit-Access Counter register"]
pub mod l2_ibus2_acs_hit_cnt;
#[doc = "L2-Cache bus2 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus2_acs_miss_cnt::R)."]
pub type L2_IBUS2_ACS_MISS_CNT = crate::Reg<l2_ibus2_acs_miss_cnt::L2_IBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus2 Miss-Access Counter register"]
pub mod l2_ibus2_acs_miss_cnt;
#[doc = "L2-Cache bus2 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus2_acs_conflict_cnt::R)."]
pub type L2_IBUS2_ACS_CONFLICT_CNT =
    crate::Reg<l2_ibus2_acs_conflict_cnt::L2_IBUS2_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus2 Conflict-Access Counter register"]
pub mod l2_ibus2_acs_conflict_cnt;
#[doc = "L2-Cache bus2 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus2_acs_nxtlvl_rd_cnt::R)."]
pub type L2_IBUS2_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_ibus2_acs_nxtlvl_rd_cnt::L2_IBUS2_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus2 Next-Level-Access Counter register"]
pub mod l2_ibus2_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus3 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus3_acs_hit_cnt::R)."]
pub type L2_IBUS3_ACS_HIT_CNT = crate::Reg<l2_ibus3_acs_hit_cnt::L2_IBUS3_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus3 Hit-Access Counter register"]
pub mod l2_ibus3_acs_hit_cnt;
#[doc = "L2-Cache bus3 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus3_acs_miss_cnt::R)."]
pub type L2_IBUS3_ACS_MISS_CNT = crate::Reg<l2_ibus3_acs_miss_cnt::L2_IBUS3_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus3 Miss-Access Counter register"]
pub mod l2_ibus3_acs_miss_cnt;
#[doc = "L2-Cache bus3 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus3_acs_conflict_cnt::R)."]
pub type L2_IBUS3_ACS_CONFLICT_CNT =
    crate::Reg<l2_ibus3_acs_conflict_cnt::L2_IBUS3_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus3 Conflict-Access Counter register"]
pub mod l2_ibus3_acs_conflict_cnt;
#[doc = "L2-Cache bus3 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_ibus3_acs_nxtlvl_rd_cnt::R)."]
pub type L2_IBUS3_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_ibus3_acs_nxtlvl_rd_cnt::L2_IBUS3_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus3 Next-Level-Access Counter register"]
pub mod l2_ibus3_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus0 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus0_acs_hit_cnt::R)."]
pub type L2_DBUS0_ACS_HIT_CNT = crate::Reg<l2_dbus0_acs_hit_cnt::L2_DBUS0_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus0 Hit-Access Counter register"]
pub mod l2_dbus0_acs_hit_cnt;
#[doc = "L2-Cache bus0 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus0_acs_miss_cnt::R)."]
pub type L2_DBUS0_ACS_MISS_CNT = crate::Reg<l2_dbus0_acs_miss_cnt::L2_DBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus0 Miss-Access Counter register"]
pub mod l2_dbus0_acs_miss_cnt;
#[doc = "L2-Cache bus0 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus0_acs_conflict_cnt::R)."]
pub type L2_DBUS0_ACS_CONFLICT_CNT =
    crate::Reg<l2_dbus0_acs_conflict_cnt::L2_DBUS0_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus0 Conflict-Access Counter register"]
pub mod l2_dbus0_acs_conflict_cnt;
#[doc = "L2-Cache bus0 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus0_acs_nxtlvl_rd_cnt::R)."]
pub type L2_DBUS0_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_dbus0_acs_nxtlvl_rd_cnt::L2_DBUS0_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus0 Next-Level-Access Counter register"]
pub mod l2_dbus0_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus0 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus0_acs_nxtlvl_wr_cnt::R)."]
pub type L2_DBUS0_ACS_NXTLVL_WR_CNT =
    crate::Reg<l2_dbus0_acs_nxtlvl_wr_cnt::L2_DBUS0_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L2-Cache bus0 WB-Access Counter register"]
pub mod l2_dbus0_acs_nxtlvl_wr_cnt;
#[doc = "L2-Cache bus1 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus1_acs_hit_cnt::R)."]
pub type L2_DBUS1_ACS_HIT_CNT = crate::Reg<l2_dbus1_acs_hit_cnt::L2_DBUS1_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus1 Hit-Access Counter register"]
pub mod l2_dbus1_acs_hit_cnt;
#[doc = "L2-Cache bus1 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus1_acs_miss_cnt::R)."]
pub type L2_DBUS1_ACS_MISS_CNT = crate::Reg<l2_dbus1_acs_miss_cnt::L2_DBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus1 Miss-Access Counter register"]
pub mod l2_dbus1_acs_miss_cnt;
#[doc = "L2-Cache bus1 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus1_acs_conflict_cnt::R)."]
pub type L2_DBUS1_ACS_CONFLICT_CNT =
    crate::Reg<l2_dbus1_acs_conflict_cnt::L2_DBUS1_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus1 Conflict-Access Counter register"]
pub mod l2_dbus1_acs_conflict_cnt;
#[doc = "L2-Cache bus1 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus1_acs_nxtlvl_rd_cnt::R)."]
pub type L2_DBUS1_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_dbus1_acs_nxtlvl_rd_cnt::L2_DBUS1_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus1 Next-Level-Access Counter register"]
pub mod l2_dbus1_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus1 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus1_acs_nxtlvl_wr_cnt::R)."]
pub type L2_DBUS1_ACS_NXTLVL_WR_CNT =
    crate::Reg<l2_dbus1_acs_nxtlvl_wr_cnt::L2_DBUS1_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L2-Cache bus1 WB-Access Counter register"]
pub mod l2_dbus1_acs_nxtlvl_wr_cnt;
#[doc = "L2-Cache bus2 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus2_acs_hit_cnt::R)."]
pub type L2_DBUS2_ACS_HIT_CNT = crate::Reg<l2_dbus2_acs_hit_cnt::L2_DBUS2_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus2 Hit-Access Counter register"]
pub mod l2_dbus2_acs_hit_cnt;
#[doc = "L2-Cache bus2 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus2_acs_miss_cnt::R)."]
pub type L2_DBUS2_ACS_MISS_CNT = crate::Reg<l2_dbus2_acs_miss_cnt::L2_DBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus2 Miss-Access Counter register"]
pub mod l2_dbus2_acs_miss_cnt;
#[doc = "L2-Cache bus2 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus2_acs_conflict_cnt::R)."]
pub type L2_DBUS2_ACS_CONFLICT_CNT =
    crate::Reg<l2_dbus2_acs_conflict_cnt::L2_DBUS2_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus2 Conflict-Access Counter register"]
pub mod l2_dbus2_acs_conflict_cnt;
#[doc = "L2-Cache bus2 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus2_acs_nxtlvl_rd_cnt::R)."]
pub type L2_DBUS2_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_dbus2_acs_nxtlvl_rd_cnt::L2_DBUS2_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus2 Next-Level-Access Counter register"]
pub mod l2_dbus2_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus2 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus2_acs_nxtlvl_wr_cnt::R)."]
pub type L2_DBUS2_ACS_NXTLVL_WR_CNT =
    crate::Reg<l2_dbus2_acs_nxtlvl_wr_cnt::L2_DBUS2_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L2-Cache bus2 WB-Access Counter register"]
pub mod l2_dbus2_acs_nxtlvl_wr_cnt;
#[doc = "L2-Cache bus3 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus3_acs_hit_cnt::R)."]
pub type L2_DBUS3_ACS_HIT_CNT = crate::Reg<l2_dbus3_acs_hit_cnt::L2_DBUS3_ACS_HIT_CNT_SPEC>;
#[doc = "L2-Cache bus3 Hit-Access Counter register"]
pub mod l2_dbus3_acs_hit_cnt;
#[doc = "L2-Cache bus3 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus3_acs_miss_cnt::R)."]
pub type L2_DBUS3_ACS_MISS_CNT = crate::Reg<l2_dbus3_acs_miss_cnt::L2_DBUS3_ACS_MISS_CNT_SPEC>;
#[doc = "L2-Cache bus3 Miss-Access Counter register"]
pub mod l2_dbus3_acs_miss_cnt;
#[doc = "L2-Cache bus3 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus3_acs_conflict_cnt::R)."]
pub type L2_DBUS3_ACS_CONFLICT_CNT =
    crate::Reg<l2_dbus3_acs_conflict_cnt::L2_DBUS3_ACS_CONFLICT_CNT_SPEC>;
#[doc = "L2-Cache bus3 Conflict-Access Counter register"]
pub mod l2_dbus3_acs_conflict_cnt;
#[doc = "L2-Cache bus3 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus3_acs_nxtlvl_rd_cnt::R)."]
pub type L2_DBUS3_ACS_NXTLVL_RD_CNT =
    crate::Reg<l2_dbus3_acs_nxtlvl_rd_cnt::L2_DBUS3_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "L2-Cache bus3 Next-Level-Access Counter register"]
pub mod l2_dbus3_acs_nxtlvl_rd_cnt;
#[doc = "L2-Cache bus3 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](l2_dbus3_acs_nxtlvl_wr_cnt::R)."]
pub type L2_DBUS3_ACS_NXTLVL_WR_CNT =
    crate::Reg<l2_dbus3_acs_nxtlvl_wr_cnt::L2_DBUS3_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "L2-Cache bus3 WB-Access Counter register"]
pub mod l2_dbus3_acs_nxtlvl_wr_cnt;
#[doc = "L2-Cache Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_acs_fail_id_attr::R)."]
pub type L2_CACHE_ACS_FAIL_ID_ATTR =
    crate::Reg<l2_cache_acs_fail_id_attr::L2_CACHE_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "L2-Cache Access Fail ID/attribution information register"]
pub mod l2_cache_acs_fail_id_attr;
#[doc = "L2-Cache Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_acs_fail_addr::R)."]
pub type L2_CACHE_ACS_FAIL_ADDR = crate::Reg<l2_cache_acs_fail_addr::L2_CACHE_ACS_FAIL_ADDR_SPEC>;
#[doc = "L2-Cache Access Fail Address information register"]
pub mod l2_cache_acs_fail_addr;
#[doc = "L1-Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_sync_preload_int_ena::R), [`W`](l2_cache_sync_preload_int_ena::W)."]
pub type L2_CACHE_SYNC_PRELOAD_INT_ENA =
    crate::Reg<l2_cache_sync_preload_int_ena::L2_CACHE_SYNC_PRELOAD_INT_ENA_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt enable register"]
pub mod l2_cache_sync_preload_int_ena;
#[doc = "Sync Preload operation Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](l2_cache_sync_preload_int_clr::W)."]
pub type L2_CACHE_SYNC_PRELOAD_INT_CLR =
    crate::Reg<l2_cache_sync_preload_int_clr::L2_CACHE_SYNC_PRELOAD_INT_CLR_SPEC>;
#[doc = "Sync Preload operation Interrupt clear register"]
pub mod l2_cache_sync_preload_int_clr;
#[doc = "Sync Preload operation Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_sync_preload_int_raw::R), [`W`](l2_cache_sync_preload_int_raw::W)."]
pub type L2_CACHE_SYNC_PRELOAD_INT_RAW =
    crate::Reg<l2_cache_sync_preload_int_raw::L2_CACHE_SYNC_PRELOAD_INT_RAW_SPEC>;
#[doc = "Sync Preload operation Interrupt raw register"]
pub mod l2_cache_sync_preload_int_raw;
#[doc = "L1-Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_sync_preload_int_st::R)."]
pub type L2_CACHE_SYNC_PRELOAD_INT_ST =
    crate::Reg<l2_cache_sync_preload_int_st::L2_CACHE_SYNC_PRELOAD_INT_ST_SPEC>;
#[doc = "L1-Cache Access Fail Interrupt status register"]
pub mod l2_cache_sync_preload_int_st;
#[doc = "Cache Sync/Preload Operation exception register\n\nRead-only, reset value `0`. Fields: [`R`](l2_cache_sync_preload_exception::R)."]
pub type L2_CACHE_SYNC_PRELOAD_EXCEPTION =
    crate::Reg<l2_cache_sync_preload_exception::L2_CACHE_SYNC_PRELOAD_EXCEPTION_SPEC>;
#[doc = "Cache Sync/Preload Operation exception register"]
pub mod l2_cache_sync_preload_exception;
#[doc = "Cache Sync Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_sync_rst_ctrl::R), [`W`](l2_cache_sync_rst_ctrl::W)."]
pub type L2_CACHE_SYNC_RST_CTRL = crate::Reg<l2_cache_sync_rst_ctrl::L2_CACHE_SYNC_RST_CTRL_SPEC>;
#[doc = "Cache Sync Reset control register"]
pub mod l2_cache_sync_rst_ctrl;
#[doc = "Cache Preload Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_preload_rst_ctrl::R), [`W`](l2_cache_preload_rst_ctrl::W)."]
pub type L2_CACHE_PRELOAD_RST_CTRL =
    crate::Reg<l2_cache_preload_rst_ctrl::L2_CACHE_PRELOAD_RST_CTRL_SPEC>;
#[doc = "Cache Preload Reset control register"]
pub mod l2_cache_preload_rst_ctrl;
#[doc = "Cache Autoload buffer clear control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_autoload_buf_clr_ctrl::R), [`W`](l2_cache_autoload_buf_clr_ctrl::W)."]
pub type L2_CACHE_AUTOLOAD_BUF_CLR_CTRL =
    crate::Reg<l2_cache_autoload_buf_clr_ctrl::L2_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>;
#[doc = "Cache Autoload buffer clear control register"]
pub mod l2_cache_autoload_buf_clr_ctrl;
#[doc = "Unallocate request buffer clear registers\n\nRead-write, reset value `0`. Fields: [`R`](l2_unallocate_buffer_clear::R), [`W`](l2_unallocate_buffer_clear::W)."]
pub type L2_UNALLOCATE_BUFFER_CLEAR =
    crate::Reg<l2_unallocate_buffer_clear::L2_UNALLOCATE_BUFFER_CLEAR_SPEC>;
#[doc = "Unallocate request buffer clear registers"]
pub mod l2_unallocate_buffer_clear;
#[doc = "L2 cache access attribute control register\n\nRead-write, reset value `0x0f`. Fields: [`R`](l2_cache_access_attr_ctrl::R), [`W`](l2_cache_access_attr_ctrl::W)."]
pub type L2_CACHE_ACCESS_ATTR_CTRL =
    crate::Reg<l2_cache_access_attr_ctrl::L2_CACHE_ACCESS_ATTR_CTRL_SPEC>;
#[doc = "L2 cache access attribute control register"]
pub mod l2_cache_access_attr_ctrl;
#[doc = "Cache Tag and Data memory Object control register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_object_ctrl::R), [`W`](l2_cache_object_ctrl::W)."]
pub type L2_CACHE_OBJECT_CTRL = crate::Reg<l2_cache_object_ctrl::L2_CACHE_OBJECT_CTRL_SPEC>;
#[doc = "Cache Tag and Data memory Object control register"]
pub mod l2_cache_object_ctrl;
#[doc = "Cache Tag and Data memory way register\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_way_object::R), [`W`](l2_cache_way_object::W)."]
pub type L2_CACHE_WAY_OBJECT = crate::Reg<l2_cache_way_object::L2_CACHE_WAY_OBJECT_SPEC>;
#[doc = "Cache Tag and Data memory way register"]
pub mod l2_cache_way_object;
#[doc = "Cache Vaddr register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](l2_cache_vaddr::R), [`W`](l2_cache_vaddr::W)."]
pub type L2_CACHE_VADDR = crate::Reg<l2_cache_vaddr::L2_CACHE_VADDR_SPEC>;
#[doc = "Cache Vaddr register"]
pub mod l2_cache_vaddr;
#[doc = "Cache Tag/data memory content register\n\nRead-write, reset value `0x03cc`. Fields: [`R`](l2_cache_debug_bus::R), [`W`](l2_cache_debug_bus::W)."]
pub type L2_CACHE_DEBUG_BUS = crate::Reg<l2_cache_debug_bus::L2_CACHE_DEBUG_BUS_SPEC>;
#[doc = "Cache Tag/data memory content register"]
pub mod l2_cache_debug_bus;
#[doc = "USED TO SPLIT L1 CACHE AND L2 CACHE\n\nRead-only, reset value `0x03d0`. Fields: [`R`](level_split1::R)."]
pub type LEVEL_SPLIT1 = crate::Reg<level_split1::LEVEL_SPLIT1_SPEC>;
#[doc = "USED TO SPLIT L1 CACHE AND L2 CACHE"]
pub mod level_split1;
#[doc = "Clock gate control register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gate control register"]
pub mod clock_gate;
#[doc = "Cache redundancy signal 0 register\n\nRead-write, reset value `0`. Fields: [`R`](redundancy_sig0::R), [`W`](redundancy_sig0::W)."]
pub type REDUNDANCY_SIG0 = crate::Reg<redundancy_sig0::REDUNDANCY_SIG0_SPEC>;
#[doc = "Cache redundancy signal 0 register"]
pub mod redundancy_sig0;
#[doc = "Cache redundancy signal 1 register\n\nRead-write, reset value `0`. Fields: [`R`](redundancy_sig1::R), [`W`](redundancy_sig1::W)."]
pub type REDUNDANCY_SIG1 = crate::Reg<redundancy_sig1::REDUNDANCY_SIG1_SPEC>;
#[doc = "Cache redundancy signal 1 register"]
pub mod redundancy_sig1;
#[doc = "Cache redundancy signal 2 register\n\nRead-write, reset value `0`. Fields: [`R`](redundancy_sig2::R), [`W`](redundancy_sig2::W)."]
pub type REDUNDANCY_SIG2 = crate::Reg<redundancy_sig2::REDUNDANCY_SIG2_SPEC>;
#[doc = "Cache redundancy signal 2 register"]
pub mod redundancy_sig2;
#[doc = "Cache redundancy signal 3 register\n\nRead-write, reset value `0`. Fields: [`R`](redundancy_sig3::R), [`W`](redundancy_sig3::W)."]
pub type REDUNDANCY_SIG3 = crate::Reg<redundancy_sig3::REDUNDANCY_SIG3_SPEC>;
#[doc = "Cache redundancy signal 3 register"]
pub mod redundancy_sig3;
#[doc = "Cache redundancy signal 0 register\n\nRead-only, reset value `0`. Fields: [`R`](redundancy_sig4::R)."]
pub type REDUNDANCY_SIG4 = crate::Reg<redundancy_sig4::REDUNDANCY_SIG4_SPEC>;
#[doc = "Cache redundancy signal 0 register"]
pub mod redundancy_sig4;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_3250`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
