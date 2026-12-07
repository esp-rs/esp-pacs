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
    #[doc = "0x00 - Instruction cache (ICache) control register"]
    #[inline(always)]
    pub const fn icache_ctrl(self) -> ICACHE_CTRL {
        unsafe { <ICACHE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Data cache control register"]
    #[inline(always)]
    pub const fn cache_ctrl(self) -> CACHE_CTRL {
        unsafe { <CACHE_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x10 - Instruction Cache CacheSize mode configure register"]
    #[inline(always)]
    pub const fn icache_cachesize_conf(self) -> ICACHE_CACHESIZE_CONF {
        unsafe { <ICACHE_CACHESIZE_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Instruction Cache BlockSize mode configure register"]
    #[inline(always)]
    pub const fn icache_blocksize_conf(self) -> ICACHE_BLOCKSIZE_CONF {
        unsafe { <ICACHE_BLOCKSIZE_CONF>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Data Cache CacheSize mode configure register"]
    #[inline(always)]
    pub const fn cache_cachesize_conf(self) -> CACHE_CACHESIZE_CONF {
        unsafe { <CACHE_CACHESIZE_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Data Cache BlockSize mode configure register"]
    #[inline(always)]
    pub const fn cache_blocksize_conf(self) -> CACHE_BLOCKSIZE_CONF {
        unsafe { <CACHE_BLOCKSIZE_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Cache wrap around control register"]
    #[inline(always)]
    pub const fn cache_wrap_around_ctrl(self) -> CACHE_WRAP_AROUND_CTRL {
        unsafe { <CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Cache wrap around control register"]
    #[inline(always)]
    pub const fn cache_miss_access_ctrl(self) -> CACHE_MISS_ACCESS_CTRL {
        unsafe { <CACHE_MISS_ACCESS_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Cache Freeze control register"]
    #[inline(always)]
    pub const fn cache_freeze_ctrl(self) -> CACHE_FREEZE_CTRL {
        unsafe { <CACHE_FREEZE_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Cache data memory access configure register"]
    #[inline(always)]
    pub const fn cache_data_mem_acs_conf(self) -> CACHE_DATA_MEM_ACS_CONF {
        unsafe { <CACHE_DATA_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Cache tag memory access configure register"]
    #[inline(always)]
    pub const fn cache_tag_mem_acs_conf(self) -> CACHE_TAG_MEM_ACS_CONF {
        unsafe { <CACHE_TAG_MEM_ACS_CONF>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x54 - Instruction Cache 2 prelock configure register"]
    #[inline(always)]
    pub const fn icache2_prelock_conf(self) -> ICACHE2_PRELOCK_CONF {
        unsafe { <ICACHE2_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Instruction Cache 2 prelock section0 address configure register"]
    #[inline(always)]
    pub const fn icache2_prelock_sct0_addr(self) -> ICACHE2_PRELOCK_SCT0_ADDR {
        unsafe { <ICACHE2_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Instruction Cache 2 prelock section1 address configure register"]
    #[inline(always)]
    pub const fn icache2_prelock_sct1_addr(self) -> ICACHE2_PRELOCK_SCT1_ADDR {
        unsafe { <ICACHE2_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Instruction Cache 2 prelock section size configure register"]
    #[inline(always)]
    pub const fn icache2_prelock_sct_size(self) -> ICACHE2_PRELOCK_SCT_SIZE {
        unsafe { <ICACHE2_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x74 - Cache prelock configure register"]
    #[inline(always)]
    pub const fn cache_prelock_conf(self) -> CACHE_PRELOCK_CONF {
        unsafe { <CACHE_PRELOCK_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Cache prelock section0 address configure register"]
    #[inline(always)]
    pub const fn cache_prelock_sct0_addr(self) -> CACHE_PRELOCK_SCT0_ADDR {
        unsafe { <CACHE_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Cache prelock section1 address configure register"]
    #[inline(always)]
    pub const fn dcache_prelock_sct1_addr(self) -> DCACHE_PRELOCK_SCT1_ADDR {
        unsafe { <DCACHE_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Cache prelock section size configure register"]
    #[inline(always)]
    pub const fn dcache_prelock_sct_size(self) -> DCACHE_PRELOCK_SCT_SIZE {
        unsafe { <DCACHE_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Lock-class (manual lock) operation control register"]
    #[inline(always)]
    pub const fn lock_ctrl(self) -> LOCK_CTRL {
        unsafe { <LOCK_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Lock (manual lock) map configure register"]
    #[inline(always)]
    pub const fn lock_map(self) -> LOCK_MAP {
        unsafe { <LOCK_MAP>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Lock (manual lock) address configure register"]
    #[inline(always)]
    pub const fn lock_addr(self) -> LOCK_ADDR {
        unsafe { <LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Lock (manual lock) size configure register"]
    #[inline(always)]
    pub const fn lock_size(self) -> LOCK_SIZE {
        unsafe { <LOCK_SIZE>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Sync-class operation control register"]
    #[inline(always)]
    pub const fn sync_ctrl(self) -> SYNC_CTRL {
        unsafe { <SYNC_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Sync map configure register"]
    #[inline(always)]
    pub const fn sync_map(self) -> SYNC_MAP {
        unsafe { <SYNC_MAP>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Sync address configure register"]
    #[inline(always)]
    pub const fn sync_addr(self) -> SYNC_ADDR {
        unsafe { <SYNC_ADDR>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Sync size configure register"]
    #[inline(always)]
    pub const fn sync_size(self) -> SYNC_SIZE {
        unsafe { <SYNC_SIZE>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xbc - Instruction Cache 2 preload-operation control register"]
    #[inline(always)]
    pub const fn icache2_preload_ctrl(self) -> ICACHE2_PRELOAD_CTRL {
        unsafe { <ICACHE2_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Instruction Cache 2 preload address configure register"]
    #[inline(always)]
    pub const fn icache2_preload_addr(self) -> ICACHE2_PRELOAD_ADDR {
        unsafe { <ICACHE2_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Instruction Cache 2 preload size configure register"]
    #[inline(always)]
    pub const fn icache2_preload_size(self) -> ICACHE2_PRELOAD_SIZE {
        unsafe { <ICACHE2_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xd4 - Cache preload-operation control register"]
    #[inline(always)]
    pub const fn cache_preload_ctrl(self) -> CACHE_PRELOAD_CTRL {
        unsafe { <CACHE_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Cache preload address configure register"]
    #[inline(always)]
    pub const fn dcache_preload_addr(self) -> DCACHE_PRELOAD_ADDR {
        unsafe { <DCACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - Cache preload size configure register"]
    #[inline(always)]
    pub const fn dcache_preload_size(self) -> DCACHE_PRELOAD_SIZE {
        unsafe { <DCACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0x108 - Instruction Cache 2 autoload-operation control register"]
    #[inline(always)]
    pub const fn icache2_autoload_ctrl(self) -> ICACHE2_AUTOLOAD_CTRL {
        unsafe { <ICACHE2_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Instruction Cache 2 autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn icache2_autoload_sct0_addr(self) -> ICACHE2_AUTOLOAD_SCT0_ADDR {
        unsafe { <ICACHE2_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Instruction Cache 2 autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn icache2_autoload_sct0_size(self) -> ICACHE2_AUTOLOAD_SCT0_SIZE {
        unsafe { <ICACHE2_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Instruction Cache 2 autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn icache2_autoload_sct1_addr(self) -> ICACHE2_AUTOLOAD_SCT1_ADDR {
        unsafe { <ICACHE2_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Instruction Cache 2 autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn icache2_autoload_sct1_size(self) -> ICACHE2_AUTOLOAD_SCT1_SIZE {
        unsafe { <ICACHE2_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x130 - Cache autoload-operation control register"]
    #[inline(always)]
    pub const fn cache_autoload_ctrl(self) -> CACHE_AUTOLOAD_CTRL {
        unsafe { <CACHE_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Cache autoload section 0 address configure register"]
    #[inline(always)]
    pub const fn cache_autoload_sct0_addr(self) -> CACHE_AUTOLOAD_SCT0_ADDR {
        unsafe { <CACHE_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - Cache autoload section 0 size configure register"]
    #[inline(always)]
    pub const fn cache_autoload_sct0_size(self) -> CACHE_AUTOLOAD_SCT0_SIZE {
        unsafe { <CACHE_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - Cache autoload section 1 address configure register"]
    #[inline(always)]
    pub const fn cache_autoload_sct1_addr(self) -> CACHE_AUTOLOAD_SCT1_ADDR {
        unsafe { <CACHE_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Cache autoload section 1 size configure register"]
    #[inline(always)]
    pub const fn cache_autoload_sct1_size(self) -> CACHE_AUTOLOAD_SCT1_SIZE {
        unsafe { <CACHE_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x154 - Cache Access Counter Interrupt enable register"]
    #[inline(always)]
    pub const fn cache_acs_cnt_int_ena(self) -> CACHE_ACS_CNT_INT_ENA {
        unsafe { <CACHE_ACS_CNT_INT_ENA>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Cache Access Counter Interrupt clear register"]
    #[inline(always)]
    pub const fn cache_acs_cnt_int_clr(self) -> CACHE_ACS_CNT_INT_CLR {
        unsafe { <CACHE_ACS_CNT_INT_CLR>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Cache Access Counter Interrupt raw register"]
    #[inline(always)]
    pub const fn cache_acs_cnt_int_raw(self) -> CACHE_ACS_CNT_INT_RAW {
        unsafe { <CACHE_ACS_CNT_INT_RAW>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Cache Access Counter Interrupt status register"]
    #[inline(always)]
    pub const fn cache_acs_cnt_int_st(self) -> CACHE_ACS_CNT_INT_ST {
        unsafe { <CACHE_ACS_CNT_INT_ST>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Cache Access Fail Configuration register"]
    #[inline(always)]
    pub const fn cache_acs_fail_ctrl(self) -> CACHE_ACS_FAIL_CTRL {
        unsafe { <CACHE_ACS_FAIL_CTRL>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn cache_acs_fail_int_ena(self) -> CACHE_ACS_FAIL_INT_ENA {
        unsafe { <CACHE_ACS_FAIL_INT_ENA>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Cache Access Fail Interrupt clear register"]
    #[inline(always)]
    pub const fn cache_acs_fail_int_clr(self) -> CACHE_ACS_FAIL_INT_CLR {
        unsafe { <CACHE_ACS_FAIL_INT_CLR>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - Cache Access Fail Interrupt raw register"]
    #[inline(always)]
    pub const fn cache_acs_fail_int_raw(self) -> CACHE_ACS_FAIL_INT_RAW {
        unsafe { <CACHE_ACS_FAIL_INT_RAW>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn cache_acs_fail_int_st(self) -> CACHE_ACS_FAIL_INT_ST {
        unsafe { <CACHE_ACS_FAIL_INT_ST>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Cache Access Counter enable and clear register"]
    #[inline(always)]
    pub const fn cache_acs_cnt_ctrl(self) -> CACHE_ACS_CNT_CTRL {
        unsafe { <CACHE_ACS_CNT_CTRL>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x19c - ICache bus2 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn ibus2_acs_hit_cnt(self) -> IBUS2_ACS_HIT_CNT {
        unsafe { <IBUS2_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - ICache bus2 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn ibus2_acs_miss_cnt(self) -> IBUS2_ACS_MISS_CNT {
        unsafe { <IBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - ICache bus2 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn ibus2_acs_conflict_cnt(self) -> IBUS2_ACS_CONFLICT_CNT {
        unsafe { <IBUS2_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - ICache bus2 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn ibus2_acs_nxtlvl_rd_cnt(self) -> IBUS2_ACS_NXTLVL_RD_CNT {
        unsafe { <IBUS2_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - ICache bus3 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn ibus3_acs_hit_cnt(self) -> IBUS3_ACS_HIT_CNT {
        unsafe { <IBUS3_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - ICache bus3 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn ibus3_acs_miss_cnt(self) -> IBUS3_ACS_MISS_CNT {
        unsafe { <IBUS3_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - ICache bus3 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn ibus3_acs_conflict_cnt(self) -> IBUS3_ACS_CONFLICT_CNT {
        unsafe { <IBUS3_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - ICache bus3 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn ibus3_acs_nxtlvl_rd_cnt(self) -> IBUS3_ACS_NXTLVL_RD_CNT {
        unsafe { <IBUS3_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - Cache bus0 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn bus0_acs_hit_cnt(self) -> BUS0_ACS_HIT_CNT {
        unsafe { <BUS0_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - Cache bus0 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn bus0_acs_miss_cnt(self) -> BUS0_ACS_MISS_CNT {
        unsafe { <BUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - Cache bus0 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn bus0_acs_conflict_cnt(self) -> BUS0_ACS_CONFLICT_CNT {
        unsafe { <BUS0_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - Cache bus0 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn dbus0_acs_nxtlvl_rd_cnt(self) -> DBUS0_ACS_NXTLVL_RD_CNT {
        unsafe { <DBUS0_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - DCache bus0 WB-Access Counter register"]
    #[inline(always)]
    pub const fn dbus0_acs_nxtlvl_wr_cnt(self) -> DBUS0_ACS_NXTLVL_WR_CNT {
        unsafe { <DBUS0_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - Cache bus1 Hit-Access Counter register"]
    #[inline(always)]
    pub const fn bus1_acs_hit_cnt(self) -> BUS1_ACS_HIT_CNT {
        unsafe { <BUS1_ACS_HIT_CNT>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - Cache bus1 Miss-Access Counter register"]
    #[inline(always)]
    pub const fn bus1_acs_miss_cnt(self) -> BUS1_ACS_MISS_CNT {
        unsafe { <BUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - Cache bus1 Conflict-Access Counter register"]
    #[inline(always)]
    pub const fn bus1_acs_conflict_cnt(self) -> BUS1_ACS_CONFLICT_CNT {
        unsafe { <BUS1_ACS_CONFLICT_CNT>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - DCache bus1 Next-Level-Access Counter register"]
    #[inline(always)]
    pub const fn dbus1_acs_nxtlvl_rd_cnt(self) -> DBUS1_ACS_NXTLVL_RD_CNT {
        unsafe { <DBUS1_ACS_NXTLVL_RD_CNT>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - DCache bus1 WB-Access Counter register"]
    #[inline(always)]
    pub const fn dbus1_acs_nxtlvl_wr_cnt(self) -> DBUS1_ACS_NXTLVL_WR_CNT {
        unsafe { <DBUS1_ACS_NXTLVL_WR_CNT>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x21c - ICache0 Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn icache2_acs_fail_id_attr(self) -> ICACHE2_ACS_FAIL_ID_ATTR {
        unsafe { <ICACHE2_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - ICache0 Access Fail Address information register"]
    #[inline(always)]
    pub const fn icache2_acs_fail_addr(self) -> ICACHE2_ACS_FAIL_ADDR {
        unsafe { <ICACHE2_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x22c - Cache Access Fail ID/attribution information register"]
    #[inline(always)]
    pub const fn dcache_acs_fail_id_attr(self) -> DCACHE_ACS_FAIL_ID_ATTR {
        unsafe { <DCACHE_ACS_FAIL_ID_ATTR>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - Cache Access Fail Address information register"]
    #[inline(always)]
    pub const fn dcache_acs_fail_addr(self) -> DCACHE_ACS_FAIL_ADDR {
        unsafe { <DCACHE_ACS_FAIL_ADDR>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - Cache Access Fail Interrupt enable register"]
    #[inline(always)]
    pub const fn cache_sync_preload_int_ena(self) -> CACHE_SYNC_PRELOAD_INT_ENA {
        unsafe { <CACHE_SYNC_PRELOAD_INT_ENA>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - Sync Preload operation Interrupt clear register"]
    #[inline(always)]
    pub const fn cache_sync_preload_int_clr(self) -> CACHE_SYNC_PRELOAD_INT_CLR {
        unsafe { <CACHE_SYNC_PRELOAD_INT_CLR>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - Sync Preload operation Interrupt raw register"]
    #[inline(always)]
    pub const fn cache_sync_preload_int_raw(self) -> CACHE_SYNC_PRELOAD_INT_RAW {
        unsafe { <CACHE_SYNC_PRELOAD_INT_RAW>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - Cache Access Fail Interrupt status register"]
    #[inline(always)]
    pub const fn cache_sync_preload_int_st(self) -> CACHE_SYNC_PRELOAD_INT_ST {
        unsafe { <CACHE_SYNC_PRELOAD_INT_ST>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - Cache Sync/Preload Operation exception register"]
    #[inline(always)]
    pub const fn cache_sync_preload_exception(self) -> CACHE_SYNC_PRELOAD_EXCEPTION {
        unsafe { <CACHE_SYNC_PRELOAD_EXCEPTION>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - Cache Sync Reset control register"]
    #[inline(always)]
    pub const fn cache_sync_rst_ctrl(self) -> CACHE_SYNC_RST_CTRL {
        unsafe { <CACHE_SYNC_RST_CTRL>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - Cache Preload Reset control register"]
    #[inline(always)]
    pub const fn cache_preload_rst_ctrl(self) -> CACHE_PRELOAD_RST_CTRL {
        unsafe { <CACHE_PRELOAD_RST_CTRL>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - Cache Autoload buffer clear control register"]
    #[inline(always)]
    pub const fn cache_autoload_buf_clr_ctrl(self) -> CACHE_AUTOLOAD_BUF_CLR_CTRL {
        unsafe { <CACHE_AUTOLOAD_BUF_CLR_CTRL>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - Unallocate request buffer clear registers"]
    #[inline(always)]
    pub const fn unallocate_buffer_clear(self) -> UNALLOCATE_BUFFER_CLEAR {
        unsafe { <UNALLOCATE_BUFFER_CLEAR>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - Cache Tag and Data memory Object control register"]
    #[inline(always)]
    pub const fn cache_object_ctrl(self) -> CACHE_OBJECT_CTRL {
        unsafe { <CACHE_OBJECT_CTRL>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - Cache Tag and Data memory way register"]
    #[inline(always)]
    pub const fn cache_way_object(self) -> CACHE_WAY_OBJECT {
        unsafe { <CACHE_WAY_OBJECT>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - Cache address register"]
    #[inline(always)]
    pub const fn cache_addr(self) -> CACHE_ADDR {
        unsafe { <CACHE_ADDR>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - Cache Tag/data memory content register"]
    #[inline(always)]
    pub const fn cache_debug_bus(self) -> CACHE_DEBUG_BUS {
        unsafe { <CACHE_DEBUG_BUS>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x3d0 - Clock gate control register"]
    #[inline(always)]
    pub const fn trace_ena(self) -> TRACE_ENA {
        unsafe { <TRACE_ENA>::from_ptr(self.ptr.wrapping_add(976).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn cache_date(self) -> CACHE_DATE {
        unsafe { <CACHE_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Instruction cache (ICache) control register\n\nRead-write, reset value `0`. Fields: [`R`](icache_ctrl::R), [`W`](icache_ctrl::W)."]
pub type ICACHE_CTRL = crate::Reg<icache_ctrl::ICACHE_CTRL_SPEC>;
#[doc = "Instruction cache (ICache) control register"]
pub mod icache_ctrl;
#[doc = "Data cache control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_ctrl::R), [`W`](cache_ctrl::W)."]
pub type CACHE_CTRL = crate::Reg<cache_ctrl::CACHE_CTRL_SPEC>;
#[doc = "Data cache control register"]
pub mod cache_ctrl;
#[doc = "Instruction Cache CacheSize mode configure register\n\nRead-only, reset value `0`. Fields: [`R`](icache_cachesize_conf::R)."]
pub type ICACHE_CACHESIZE_CONF = crate::Reg<icache_cachesize_conf::ICACHE_CACHESIZE_CONF_SPEC>;
#[doc = "Instruction Cache CacheSize mode configure register"]
pub mod icache_cachesize_conf;
#[doc = "Instruction Cache BlockSize mode configure register\n\nRead-only, reset value `0`. Fields: [`R`](icache_blocksize_conf::R)."]
pub type ICACHE_BLOCKSIZE_CONF = crate::Reg<icache_blocksize_conf::ICACHE_BLOCKSIZE_CONF_SPEC>;
#[doc = "Instruction Cache BlockSize mode configure register"]
pub mod icache_blocksize_conf;
#[doc = "Data Cache CacheSize mode configure register\n\nRead-only, reset value `0`. Fields: [`R`](cache_cachesize_conf::R)."]
pub type CACHE_CACHESIZE_CONF = crate::Reg<cache_cachesize_conf::CACHE_CACHESIZE_CONF_SPEC>;
#[doc = "Data Cache CacheSize mode configure register"]
pub mod cache_cachesize_conf;
#[doc = "Data Cache BlockSize mode configure register\n\nRead-only, reset value `0`. Fields: [`R`](cache_blocksize_conf::R)."]
pub type CACHE_BLOCKSIZE_CONF = crate::Reg<cache_blocksize_conf::CACHE_BLOCKSIZE_CONF_SPEC>;
#[doc = "Data Cache BlockSize mode configure register"]
pub mod cache_blocksize_conf;
#[doc = "Cache wrap around control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_wrap_around_ctrl::R), [`W`](cache_wrap_around_ctrl::W)."]
pub type CACHE_WRAP_AROUND_CTRL = crate::Reg<cache_wrap_around_ctrl::CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "Cache wrap around control register"]
pub mod cache_wrap_around_ctrl;
#[doc = "Cache wrap around control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_miss_access_ctrl::R), [`W`](cache_miss_access_ctrl::W)."]
pub type CACHE_MISS_ACCESS_CTRL = crate::Reg<cache_miss_access_ctrl::CACHE_MISS_ACCESS_CTRL_SPEC>;
#[doc = "Cache wrap around control register"]
pub mod cache_miss_access_ctrl;
#[doc = "Cache Freeze control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_freeze_ctrl::R), [`W`](cache_freeze_ctrl::W)."]
pub type CACHE_FREEZE_CTRL = crate::Reg<cache_freeze_ctrl::CACHE_FREEZE_CTRL_SPEC>;
#[doc = "Cache Freeze control register"]
pub mod cache_freeze_ctrl;
#[doc = "Cache data memory access configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_data_mem_acs_conf::R), [`W`](cache_data_mem_acs_conf::W)."]
pub type CACHE_DATA_MEM_ACS_CONF =
    crate::Reg<cache_data_mem_acs_conf::CACHE_DATA_MEM_ACS_CONF_SPEC>;
#[doc = "Cache data memory access configure register"]
pub mod cache_data_mem_acs_conf;
#[doc = "Cache tag memory access configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_mem_acs_conf::R), [`W`](cache_tag_mem_acs_conf::W)."]
pub type CACHE_TAG_MEM_ACS_CONF = crate::Reg<cache_tag_mem_acs_conf::CACHE_TAG_MEM_ACS_CONF_SPEC>;
#[doc = "Cache tag memory access configure register"]
pub mod cache_tag_mem_acs_conf;
#[doc = "Instruction Cache 2 prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_prelock_conf::R), [`W`](icache2_prelock_conf::W)."]
pub type ICACHE2_PRELOCK_CONF = crate::Reg<icache2_prelock_conf::ICACHE2_PRELOCK_CONF_SPEC>;
#[doc = "Instruction Cache 2 prelock configure register"]
pub mod icache2_prelock_conf;
#[doc = "Instruction Cache 2 prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_prelock_sct0_addr::R), [`W`](icache2_prelock_sct0_addr::W)."]
pub type ICACHE2_PRELOCK_SCT0_ADDR =
    crate::Reg<icache2_prelock_sct0_addr::ICACHE2_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "Instruction Cache 2 prelock section0 address configure register"]
pub mod icache2_prelock_sct0_addr;
#[doc = "Instruction Cache 2 prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_prelock_sct1_addr::R), [`W`](icache2_prelock_sct1_addr::W)."]
pub type ICACHE2_PRELOCK_SCT1_ADDR =
    crate::Reg<icache2_prelock_sct1_addr::ICACHE2_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "Instruction Cache 2 prelock section1 address configure register"]
pub mod icache2_prelock_sct1_addr;
#[doc = "Instruction Cache 2 prelock section size configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_prelock_sct_size::R), [`W`](icache2_prelock_sct_size::W)."]
pub type ICACHE2_PRELOCK_SCT_SIZE =
    crate::Reg<icache2_prelock_sct_size::ICACHE2_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "Instruction Cache 2 prelock section size configure register"]
pub mod icache2_prelock_sct_size;
#[doc = "Cache prelock configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_prelock_conf::R), [`W`](cache_prelock_conf::W)."]
pub type CACHE_PRELOCK_CONF = crate::Reg<cache_prelock_conf::CACHE_PRELOCK_CONF_SPEC>;
#[doc = "Cache prelock configure register"]
pub mod cache_prelock_conf;
#[doc = "Cache prelock section0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_prelock_sct0_addr::R), [`W`](cache_prelock_sct0_addr::W)."]
pub type CACHE_PRELOCK_SCT0_ADDR =
    crate::Reg<cache_prelock_sct0_addr::CACHE_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "Cache prelock section0 address configure register"]
pub mod cache_prelock_sct0_addr;
#[doc = "Cache prelock section1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_sct1_addr::R), [`W`](dcache_prelock_sct1_addr::W)."]
pub type DCACHE_PRELOCK_SCT1_ADDR =
    crate::Reg<dcache_prelock_sct1_addr::DCACHE_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "Cache prelock section1 address configure register"]
pub mod dcache_prelock_sct1_addr;
#[doc = "Cache prelock section size configure register\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_sct_size::R), [`W`](dcache_prelock_sct_size::W)."]
pub type DCACHE_PRELOCK_SCT_SIZE =
    crate::Reg<dcache_prelock_sct_size::DCACHE_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "Cache prelock section size configure register"]
pub mod dcache_prelock_sct_size;
#[doc = "Lock-class (manual lock) operation control register\n\nRead-write, reset value `0`. Fields: [`R`](lock_ctrl::R), [`W`](lock_ctrl::W)."]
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
#[doc = "Sync-class operation control register\n\nRead-write, reset value `0`. Fields: [`R`](sync_ctrl::R), [`W`](sync_ctrl::W)."]
pub type SYNC_CTRL = crate::Reg<sync_ctrl::SYNC_CTRL_SPEC>;
#[doc = "Sync-class operation control register"]
pub mod sync_ctrl;
#[doc = "Sync map configure register\n\nRead-write, reset value `0`. Fields: [`R`](sync_map::R), [`W`](sync_map::W)."]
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
#[doc = "Instruction Cache 2 preload-operation control register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_preload_ctrl::R), [`W`](icache2_preload_ctrl::W)."]
pub type ICACHE2_PRELOAD_CTRL = crate::Reg<icache2_preload_ctrl::ICACHE2_PRELOAD_CTRL_SPEC>;
#[doc = "Instruction Cache 2 preload-operation control register"]
pub mod icache2_preload_ctrl;
#[doc = "Instruction Cache 2 preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_preload_addr::R), [`W`](icache2_preload_addr::W)."]
pub type ICACHE2_PRELOAD_ADDR = crate::Reg<icache2_preload_addr::ICACHE2_PRELOAD_ADDR_SPEC>;
#[doc = "Instruction Cache 2 preload address configure register"]
pub mod icache2_preload_addr;
#[doc = "Instruction Cache 2 preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_preload_size::R), [`W`](icache2_preload_size::W)."]
pub type ICACHE2_PRELOAD_SIZE = crate::Reg<icache2_preload_size::ICACHE2_PRELOAD_SIZE_SPEC>;
#[doc = "Instruction Cache 2 preload size configure register"]
pub mod icache2_preload_size;
#[doc = "Cache preload-operation control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_preload_ctrl::R), [`W`](cache_preload_ctrl::W)."]
pub type CACHE_PRELOAD_CTRL = crate::Reg<cache_preload_ctrl::CACHE_PRELOAD_CTRL_SPEC>;
#[doc = "Cache preload-operation control register"]
pub mod cache_preload_ctrl;
#[doc = "Cache preload address configure register\n\nRead-write, reset value `0`. Fields: [`R`](dcache_preload_addr::R), [`W`](dcache_preload_addr::W)."]
pub type DCACHE_PRELOAD_ADDR = crate::Reg<dcache_preload_addr::DCACHE_PRELOAD_ADDR_SPEC>;
#[doc = "Cache preload address configure register"]
pub mod dcache_preload_addr;
#[doc = "Cache preload size configure register\n\nRead-write, reset value `0`. Fields: [`R`](dcache_preload_size::R), [`W`](dcache_preload_size::W)."]
pub type DCACHE_PRELOAD_SIZE = crate::Reg<dcache_preload_size::DCACHE_PRELOAD_SIZE_SPEC>;
#[doc = "Cache preload size configure register"]
pub mod dcache_preload_size;
#[doc = "Instruction Cache 2 autoload-operation control register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_autoload_ctrl::R), [`W`](icache2_autoload_ctrl::W)."]
pub type ICACHE2_AUTOLOAD_CTRL = crate::Reg<icache2_autoload_ctrl::ICACHE2_AUTOLOAD_CTRL_SPEC>;
#[doc = "Instruction Cache 2 autoload-operation control register"]
pub mod icache2_autoload_ctrl;
#[doc = "Instruction Cache 2 autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_autoload_sct0_addr::R), [`W`](icache2_autoload_sct0_addr::W)."]
pub type ICACHE2_AUTOLOAD_SCT0_ADDR =
    crate::Reg<icache2_autoload_sct0_addr::ICACHE2_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "Instruction Cache 2 autoload section 0 address configure register"]
pub mod icache2_autoload_sct0_addr;
#[doc = "Instruction Cache 2 autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_autoload_sct0_size::R), [`W`](icache2_autoload_sct0_size::W)."]
pub type ICACHE2_AUTOLOAD_SCT0_SIZE =
    crate::Reg<icache2_autoload_sct0_size::ICACHE2_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "Instruction Cache 2 autoload section 0 size configure register"]
pub mod icache2_autoload_sct0_size;
#[doc = "Instruction Cache 2 autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_autoload_sct1_addr::R), [`W`](icache2_autoload_sct1_addr::W)."]
pub type ICACHE2_AUTOLOAD_SCT1_ADDR =
    crate::Reg<icache2_autoload_sct1_addr::ICACHE2_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "Instruction Cache 2 autoload section 1 address configure register"]
pub mod icache2_autoload_sct1_addr;
#[doc = "Instruction Cache 2 autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](icache2_autoload_sct1_size::R), [`W`](icache2_autoload_sct1_size::W)."]
pub type ICACHE2_AUTOLOAD_SCT1_SIZE =
    crate::Reg<icache2_autoload_sct1_size::ICACHE2_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "Instruction Cache 2 autoload section 1 size configure register"]
pub mod icache2_autoload_sct1_size;
#[doc = "Cache autoload-operation control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_ctrl::R), [`W`](cache_autoload_ctrl::W)."]
pub type CACHE_AUTOLOAD_CTRL = crate::Reg<cache_autoload_ctrl::CACHE_AUTOLOAD_CTRL_SPEC>;
#[doc = "Cache autoload-operation control register"]
pub mod cache_autoload_ctrl;
#[doc = "Cache autoload section 0 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_sct0_addr::R), [`W`](cache_autoload_sct0_addr::W)."]
pub type CACHE_AUTOLOAD_SCT0_ADDR =
    crate::Reg<cache_autoload_sct0_addr::CACHE_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "Cache autoload section 0 address configure register"]
pub mod cache_autoload_sct0_addr;
#[doc = "Cache autoload section 0 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_sct0_size::R), [`W`](cache_autoload_sct0_size::W)."]
pub type CACHE_AUTOLOAD_SCT0_SIZE =
    crate::Reg<cache_autoload_sct0_size::CACHE_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "Cache autoload section 0 size configure register"]
pub mod cache_autoload_sct0_size;
#[doc = "Cache autoload section 1 address configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_sct1_addr::R), [`W`](cache_autoload_sct1_addr::W)."]
pub type CACHE_AUTOLOAD_SCT1_ADDR =
    crate::Reg<cache_autoload_sct1_addr::CACHE_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "Cache autoload section 1 address configure register"]
pub mod cache_autoload_sct1_addr;
#[doc = "Cache autoload section 1 size configure register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_sct1_size::R), [`W`](cache_autoload_sct1_size::W)."]
pub type CACHE_AUTOLOAD_SCT1_SIZE =
    crate::Reg<cache_autoload_sct1_size::CACHE_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "Cache autoload section 1 size configure register"]
pub mod cache_autoload_sct1_size;
#[doc = "Cache Access Counter Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_cnt_int_ena::R), [`W`](cache_acs_cnt_int_ena::W)."]
pub type CACHE_ACS_CNT_INT_ENA = crate::Reg<cache_acs_cnt_int_ena::CACHE_ACS_CNT_INT_ENA_SPEC>;
#[doc = "Cache Access Counter Interrupt enable register"]
pub mod cache_acs_cnt_int_ena;
#[doc = "Cache Access Counter Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](cache_acs_cnt_int_clr::W)."]
pub type CACHE_ACS_CNT_INT_CLR = crate::Reg<cache_acs_cnt_int_clr::CACHE_ACS_CNT_INT_CLR_SPEC>;
#[doc = "Cache Access Counter Interrupt clear register"]
pub mod cache_acs_cnt_int_clr;
#[doc = "Cache Access Counter Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_cnt_int_raw::R), [`W`](cache_acs_cnt_int_raw::W)."]
pub type CACHE_ACS_CNT_INT_RAW = crate::Reg<cache_acs_cnt_int_raw::CACHE_ACS_CNT_INT_RAW_SPEC>;
#[doc = "Cache Access Counter Interrupt raw register"]
pub mod cache_acs_cnt_int_raw;
#[doc = "Cache Access Counter Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](cache_acs_cnt_int_st::R)."]
pub type CACHE_ACS_CNT_INT_ST = crate::Reg<cache_acs_cnt_int_st::CACHE_ACS_CNT_INT_ST_SPEC>;
#[doc = "Cache Access Counter Interrupt status register"]
pub mod cache_acs_cnt_int_st;
#[doc = "Cache Access Fail Configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_fail_ctrl::R), [`W`](cache_acs_fail_ctrl::W)."]
pub type CACHE_ACS_FAIL_CTRL = crate::Reg<cache_acs_fail_ctrl::CACHE_ACS_FAIL_CTRL_SPEC>;
#[doc = "Cache Access Fail Configuration register"]
pub mod cache_acs_fail_ctrl;
#[doc = "Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_fail_int_ena::R), [`W`](cache_acs_fail_int_ena::W)."]
pub type CACHE_ACS_FAIL_INT_ENA = crate::Reg<cache_acs_fail_int_ena::CACHE_ACS_FAIL_INT_ENA_SPEC>;
#[doc = "Cache Access Fail Interrupt enable register"]
pub mod cache_acs_fail_int_ena;
#[doc = "Cache Access Fail Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](cache_acs_fail_int_clr::W)."]
pub type CACHE_ACS_FAIL_INT_CLR = crate::Reg<cache_acs_fail_int_clr::CACHE_ACS_FAIL_INT_CLR_SPEC>;
#[doc = "Cache Access Fail Interrupt clear register"]
pub mod cache_acs_fail_int_clr;
#[doc = "Cache Access Fail Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_fail_int_raw::R), [`W`](cache_acs_fail_int_raw::W)."]
pub type CACHE_ACS_FAIL_INT_RAW = crate::Reg<cache_acs_fail_int_raw::CACHE_ACS_FAIL_INT_RAW_SPEC>;
#[doc = "Cache Access Fail Interrupt raw register"]
pub mod cache_acs_fail_int_raw;
#[doc = "Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](cache_acs_fail_int_st::R)."]
pub type CACHE_ACS_FAIL_INT_ST = crate::Reg<cache_acs_fail_int_st::CACHE_ACS_FAIL_INT_ST_SPEC>;
#[doc = "Cache Access Fail Interrupt status register"]
pub mod cache_acs_fail_int_st;
#[doc = "Cache Access Counter enable and clear register\n\nRead-write, reset value `0`. Fields: [`R`](cache_acs_cnt_ctrl::R), [`W`](cache_acs_cnt_ctrl::W)."]
pub type CACHE_ACS_CNT_CTRL = crate::Reg<cache_acs_cnt_ctrl::CACHE_ACS_CNT_CTRL_SPEC>;
#[doc = "Cache Access Counter enable and clear register"]
pub mod cache_acs_cnt_ctrl;
#[doc = "ICache bus2 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_hit_cnt::R)."]
pub type IBUS2_ACS_HIT_CNT = crate::Reg<ibus2_acs_hit_cnt::IBUS2_ACS_HIT_CNT_SPEC>;
#[doc = "ICache bus2 Hit-Access Counter register"]
pub mod ibus2_acs_hit_cnt;
#[doc = "ICache bus2 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_miss_cnt::R)."]
pub type IBUS2_ACS_MISS_CNT = crate::Reg<ibus2_acs_miss_cnt::IBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "ICache bus2 Miss-Access Counter register"]
pub mod ibus2_acs_miss_cnt;
#[doc = "ICache bus2 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_conflict_cnt::R)."]
pub type IBUS2_ACS_CONFLICT_CNT = crate::Reg<ibus2_acs_conflict_cnt::IBUS2_ACS_CONFLICT_CNT_SPEC>;
#[doc = "ICache bus2 Conflict-Access Counter register"]
pub mod ibus2_acs_conflict_cnt;
#[doc = "ICache bus2 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_nxtlvl_rd_cnt::R)."]
pub type IBUS2_ACS_NXTLVL_RD_CNT =
    crate::Reg<ibus2_acs_nxtlvl_rd_cnt::IBUS2_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "ICache bus2 Next-Level-Access Counter register"]
pub mod ibus2_acs_nxtlvl_rd_cnt;
#[doc = "ICache bus3 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus3_acs_hit_cnt::R)."]
pub type IBUS3_ACS_HIT_CNT = crate::Reg<ibus3_acs_hit_cnt::IBUS3_ACS_HIT_CNT_SPEC>;
#[doc = "ICache bus3 Hit-Access Counter register"]
pub mod ibus3_acs_hit_cnt;
#[doc = "ICache bus3 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus3_acs_miss_cnt::R)."]
pub type IBUS3_ACS_MISS_CNT = crate::Reg<ibus3_acs_miss_cnt::IBUS3_ACS_MISS_CNT_SPEC>;
#[doc = "ICache bus3 Miss-Access Counter register"]
pub mod ibus3_acs_miss_cnt;
#[doc = "ICache bus3 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus3_acs_conflict_cnt::R)."]
pub type IBUS3_ACS_CONFLICT_CNT = crate::Reg<ibus3_acs_conflict_cnt::IBUS3_ACS_CONFLICT_CNT_SPEC>;
#[doc = "ICache bus3 Conflict-Access Counter register"]
pub mod ibus3_acs_conflict_cnt;
#[doc = "ICache bus3 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](ibus3_acs_nxtlvl_rd_cnt::R)."]
pub type IBUS3_ACS_NXTLVL_RD_CNT =
    crate::Reg<ibus3_acs_nxtlvl_rd_cnt::IBUS3_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "ICache bus3 Next-Level-Access Counter register"]
pub mod ibus3_acs_nxtlvl_rd_cnt;
#[doc = "Cache bus0 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus0_acs_hit_cnt::R)."]
pub type BUS0_ACS_HIT_CNT = crate::Reg<bus0_acs_hit_cnt::BUS0_ACS_HIT_CNT_SPEC>;
#[doc = "Cache bus0 Hit-Access Counter register"]
pub mod bus0_acs_hit_cnt;
#[doc = "Cache bus0 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus0_acs_miss_cnt::R)."]
pub type BUS0_ACS_MISS_CNT = crate::Reg<bus0_acs_miss_cnt::BUS0_ACS_MISS_CNT_SPEC>;
#[doc = "Cache bus0 Miss-Access Counter register"]
pub mod bus0_acs_miss_cnt;
#[doc = "Cache bus0 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus0_acs_conflict_cnt::R)."]
pub type BUS0_ACS_CONFLICT_CNT = crate::Reg<bus0_acs_conflict_cnt::BUS0_ACS_CONFLICT_CNT_SPEC>;
#[doc = "Cache bus0 Conflict-Access Counter register"]
pub mod bus0_acs_conflict_cnt;
#[doc = "Cache bus0 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_acs_nxtlvl_rd_cnt::R)."]
pub type DBUS0_ACS_NXTLVL_RD_CNT =
    crate::Reg<dbus0_acs_nxtlvl_rd_cnt::DBUS0_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "Cache bus0 Next-Level-Access Counter register"]
pub mod dbus0_acs_nxtlvl_rd_cnt;
#[doc = "DCache bus0 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_acs_nxtlvl_wr_cnt::R)."]
pub type DBUS0_ACS_NXTLVL_WR_CNT =
    crate::Reg<dbus0_acs_nxtlvl_wr_cnt::DBUS0_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "DCache bus0 WB-Access Counter register"]
pub mod dbus0_acs_nxtlvl_wr_cnt;
#[doc = "Cache bus1 Hit-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus1_acs_hit_cnt::R)."]
pub type BUS1_ACS_HIT_CNT = crate::Reg<bus1_acs_hit_cnt::BUS1_ACS_HIT_CNT_SPEC>;
#[doc = "Cache bus1 Hit-Access Counter register"]
pub mod bus1_acs_hit_cnt;
#[doc = "Cache bus1 Miss-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus1_acs_miss_cnt::R)."]
pub type BUS1_ACS_MISS_CNT = crate::Reg<bus1_acs_miss_cnt::BUS1_ACS_MISS_CNT_SPEC>;
#[doc = "Cache bus1 Miss-Access Counter register"]
pub mod bus1_acs_miss_cnt;
#[doc = "Cache bus1 Conflict-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](bus1_acs_conflict_cnt::R)."]
pub type BUS1_ACS_CONFLICT_CNT = crate::Reg<bus1_acs_conflict_cnt::BUS1_ACS_CONFLICT_CNT_SPEC>;
#[doc = "Cache bus1 Conflict-Access Counter register"]
pub mod bus1_acs_conflict_cnt;
#[doc = "DCache bus1 Next-Level-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_acs_nxtlvl_rd_cnt::R)."]
pub type DBUS1_ACS_NXTLVL_RD_CNT =
    crate::Reg<dbus1_acs_nxtlvl_rd_cnt::DBUS1_ACS_NXTLVL_RD_CNT_SPEC>;
#[doc = "DCache bus1 Next-Level-Access Counter register"]
pub mod dbus1_acs_nxtlvl_rd_cnt;
#[doc = "DCache bus1 WB-Access Counter register\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_acs_nxtlvl_wr_cnt::R)."]
pub type DBUS1_ACS_NXTLVL_WR_CNT =
    crate::Reg<dbus1_acs_nxtlvl_wr_cnt::DBUS1_ACS_NXTLVL_WR_CNT_SPEC>;
#[doc = "DCache bus1 WB-Access Counter register"]
pub mod dbus1_acs_nxtlvl_wr_cnt;
#[doc = "ICache0 Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](icache2_acs_fail_id_attr::R)."]
pub type ICACHE2_ACS_FAIL_ID_ATTR =
    crate::Reg<icache2_acs_fail_id_attr::ICACHE2_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "ICache0 Access Fail ID/attribution information register"]
pub mod icache2_acs_fail_id_attr;
#[doc = "ICache0 Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](icache2_acs_fail_addr::R)."]
pub type ICACHE2_ACS_FAIL_ADDR = crate::Reg<icache2_acs_fail_addr::ICACHE2_ACS_FAIL_ADDR_SPEC>;
#[doc = "ICache0 Access Fail Address information register"]
pub mod icache2_acs_fail_addr;
#[doc = "Cache Access Fail ID/attribution information register\n\nRead-only, reset value `0`. Fields: [`R`](dcache_acs_fail_id_attr::R)."]
pub type DCACHE_ACS_FAIL_ID_ATTR =
    crate::Reg<dcache_acs_fail_id_attr::DCACHE_ACS_FAIL_ID_ATTR_SPEC>;
#[doc = "Cache Access Fail ID/attribution information register"]
pub mod dcache_acs_fail_id_attr;
#[doc = "Cache Access Fail Address information register\n\nRead-only, reset value `0`. Fields: [`R`](dcache_acs_fail_addr::R)."]
pub type DCACHE_ACS_FAIL_ADDR = crate::Reg<dcache_acs_fail_addr::DCACHE_ACS_FAIL_ADDR_SPEC>;
#[doc = "Cache Access Fail Address information register"]
pub mod dcache_acs_fail_addr;
#[doc = "Cache Access Fail Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_preload_int_ena::R), [`W`](cache_sync_preload_int_ena::W)."]
pub type CACHE_SYNC_PRELOAD_INT_ENA =
    crate::Reg<cache_sync_preload_int_ena::CACHE_SYNC_PRELOAD_INT_ENA_SPEC>;
#[doc = "Cache Access Fail Interrupt enable register"]
pub mod cache_sync_preload_int_ena;
#[doc = "Sync Preload operation Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](cache_sync_preload_int_clr::W)."]
pub type CACHE_SYNC_PRELOAD_INT_CLR =
    crate::Reg<cache_sync_preload_int_clr::CACHE_SYNC_PRELOAD_INT_CLR_SPEC>;
#[doc = "Sync Preload operation Interrupt clear register"]
pub mod cache_sync_preload_int_clr;
#[doc = "Sync Preload operation Interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_preload_int_raw::R), [`W`](cache_sync_preload_int_raw::W)."]
pub type CACHE_SYNC_PRELOAD_INT_RAW =
    crate::Reg<cache_sync_preload_int_raw::CACHE_SYNC_PRELOAD_INT_RAW_SPEC>;
#[doc = "Sync Preload operation Interrupt raw register"]
pub mod cache_sync_preload_int_raw;
#[doc = "Cache Access Fail Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](cache_sync_preload_int_st::R)."]
pub type CACHE_SYNC_PRELOAD_INT_ST =
    crate::Reg<cache_sync_preload_int_st::CACHE_SYNC_PRELOAD_INT_ST_SPEC>;
#[doc = "Cache Access Fail Interrupt status register"]
pub mod cache_sync_preload_int_st;
#[doc = "Cache Sync/Preload Operation exception register\n\nRead-only, reset value `0`. Fields: [`R`](cache_sync_preload_exception::R)."]
pub type CACHE_SYNC_PRELOAD_EXCEPTION =
    crate::Reg<cache_sync_preload_exception::CACHE_SYNC_PRELOAD_EXCEPTION_SPEC>;
#[doc = "Cache Sync/Preload Operation exception register"]
pub mod cache_sync_preload_exception;
#[doc = "Cache Sync Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_rst_ctrl::R), [`W`](cache_sync_rst_ctrl::W)."]
pub type CACHE_SYNC_RST_CTRL = crate::Reg<cache_sync_rst_ctrl::CACHE_SYNC_RST_CTRL_SPEC>;
#[doc = "Cache Sync Reset control register"]
pub mod cache_sync_rst_ctrl;
#[doc = "Cache Preload Reset control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_preload_rst_ctrl::R), [`W`](cache_preload_rst_ctrl::W)."]
pub type CACHE_PRELOAD_RST_CTRL = crate::Reg<cache_preload_rst_ctrl::CACHE_PRELOAD_RST_CTRL_SPEC>;
#[doc = "Cache Preload Reset control register"]
pub mod cache_preload_rst_ctrl;
#[doc = "Cache Autoload buffer clear control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_autoload_buf_clr_ctrl::R), [`W`](cache_autoload_buf_clr_ctrl::W)."]
pub type CACHE_AUTOLOAD_BUF_CLR_CTRL =
    crate::Reg<cache_autoload_buf_clr_ctrl::CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>;
#[doc = "Cache Autoload buffer clear control register"]
pub mod cache_autoload_buf_clr_ctrl;
#[doc = "Unallocate request buffer clear registers\n\nRead-write, reset value `0`. Fields: [`R`](unallocate_buffer_clear::R), [`W`](unallocate_buffer_clear::W)."]
pub type UNALLOCATE_BUFFER_CLEAR =
    crate::Reg<unallocate_buffer_clear::UNALLOCATE_BUFFER_CLEAR_SPEC>;
#[doc = "Unallocate request buffer clear registers"]
pub mod unallocate_buffer_clear;
#[doc = "Cache Tag and Data memory Object control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_object_ctrl::R), [`W`](cache_object_ctrl::W)."]
pub type CACHE_OBJECT_CTRL = crate::Reg<cache_object_ctrl::CACHE_OBJECT_CTRL_SPEC>;
#[doc = "Cache Tag and Data memory Object control register"]
pub mod cache_object_ctrl;
#[doc = "Cache Tag and Data memory way register\n\nRead-write, reset value `0`. Fields: [`R`](cache_way_object::R), [`W`](cache_way_object::W)."]
pub type CACHE_WAY_OBJECT = crate::Reg<cache_way_object::CACHE_WAY_OBJECT_SPEC>;
#[doc = "Cache Tag and Data memory way register"]
pub mod cache_way_object;
#[doc = "Cache address register\n\nRead-write, reset value `0`. Fields: [`R`](cache_addr::R), [`W`](cache_addr::W)."]
pub type CACHE_ADDR = crate::Reg<cache_addr::CACHE_ADDR_SPEC>;
#[doc = "Cache address register"]
pub mod cache_addr;
#[doc = "Cache Tag/data memory content register\n\nRead-write, reset value `0`. Fields: [`R`](cache_debug_bus::R), [`W`](cache_debug_bus::W)."]
pub type CACHE_DEBUG_BUS = crate::Reg<cache_debug_bus::CACHE_DEBUG_BUS_SPEC>;
#[doc = "Cache Tag/data memory content register"]
pub mod cache_debug_bus;
#[doc = "Clock gate control register\n\nRead-write, reset value `0`. Fields: [`R`](trace_ena::R), [`W`](trace_ena::W)."]
pub type TRACE_ENA = crate::Reg<trace_ena::TRACE_ENA_SPEC>;
#[doc = "Clock gate control register"]
pub mod trace_ena;
pub use crate::aes::{date as cache_date, DATE as CACHE_DATE};
