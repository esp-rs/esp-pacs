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
    #[doc = "0x00 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_ctrl(self) -> DCACHE_CTRL {
        unsafe { <DCACHE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_ctrl1(self) -> DCACHE_CTRL1 {
        unsafe { <DCACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_tag_power_ctrl(self) -> DCACHE_TAG_POWER_CTRL {
        unsafe { <DCACHE_TAG_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_prelock_ctrl(self) -> DCACHE_PRELOCK_CTRL {
        unsafe { <DCACHE_PRELOCK_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_prelock_sct0_addr(self) -> DCACHE_PRELOCK_SCT0_ADDR {
        unsafe { <DCACHE_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_prelock_sct1_addr(self) -> DCACHE_PRELOCK_SCT1_ADDR {
        unsafe { <DCACHE_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_prelock_sct_size(self) -> DCACHE_PRELOCK_SCT_SIZE {
        unsafe { <DCACHE_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_lock_ctrl(self) -> DCACHE_LOCK_CTRL {
        unsafe { <DCACHE_LOCK_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_lock_addr(self) -> DCACHE_LOCK_ADDR {
        unsafe { <DCACHE_LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_lock_size(self) -> DCACHE_LOCK_SIZE {
        unsafe { <DCACHE_LOCK_SIZE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_sync_ctrl(self) -> DCACHE_SYNC_CTRL {
        unsafe { <DCACHE_SYNC_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_sync_addr(self) -> DCACHE_SYNC_ADDR {
        unsafe { <DCACHE_SYNC_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_sync_size(self) -> DCACHE_SYNC_SIZE {
        unsafe { <DCACHE_SYNC_SIZE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_occupy_ctrl(self) -> DCACHE_OCCUPY_CTRL {
        unsafe { <DCACHE_OCCUPY_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_occupy_addr(self) -> DCACHE_OCCUPY_ADDR {
        unsafe { <DCACHE_OCCUPY_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_occupy_size(self) -> DCACHE_OCCUPY_SIZE {
        unsafe { <DCACHE_OCCUPY_SIZE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_preload_ctrl(self) -> DCACHE_PRELOAD_CTRL {
        unsafe { <DCACHE_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_preload_addr(self) -> DCACHE_PRELOAD_ADDR {
        unsafe { <DCACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_preload_size(self) -> DCACHE_PRELOAD_SIZE {
        unsafe { <DCACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_autoload_ctrl(self) -> DCACHE_AUTOLOAD_CTRL {
        unsafe { <DCACHE_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_autoload_sct0_addr(self) -> DCACHE_AUTOLOAD_SCT0_ADDR {
        unsafe { <DCACHE_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_autoload_sct0_size(self) -> DCACHE_AUTOLOAD_SCT0_SIZE {
        unsafe { <DCACHE_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_autoload_sct1_addr(self) -> DCACHE_AUTOLOAD_SCT1_ADDR {
        unsafe { <DCACHE_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_autoload_sct1_size(self) -> DCACHE_AUTOLOAD_SCT1_SIZE {
        unsafe { <DCACHE_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_ctrl(self) -> ICACHE_CTRL {
        unsafe { <ICACHE_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_ctrl1(self) -> ICACHE_CTRL1 {
        unsafe { <ICACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_tag_power_ctrl(self) -> ICACHE_TAG_POWER_CTRL {
        unsafe { <ICACHE_TAG_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_prelock_ctrl(self) -> ICACHE_PRELOCK_CTRL {
        unsafe { <ICACHE_PRELOCK_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_prelock_sct0_addr(self) -> ICACHE_PRELOCK_SCT0_ADDR {
        unsafe { <ICACHE_PRELOCK_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_prelock_sct1_addr(self) -> ICACHE_PRELOCK_SCT1_ADDR {
        unsafe { <ICACHE_PRELOCK_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_prelock_sct_size(self) -> ICACHE_PRELOCK_SCT_SIZE {
        unsafe { <ICACHE_PRELOCK_SCT_SIZE>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_lock_ctrl(self) -> ICACHE_LOCK_CTRL {
        unsafe { <ICACHE_LOCK_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_lock_addr(self) -> ICACHE_LOCK_ADDR {
        unsafe { <ICACHE_LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_lock_size(self) -> ICACHE_LOCK_SIZE {
        unsafe { <ICACHE_LOCK_SIZE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_sync_ctrl(self) -> ICACHE_SYNC_CTRL {
        unsafe { <ICACHE_SYNC_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_sync_addr(self) -> ICACHE_SYNC_ADDR {
        unsafe { <ICACHE_SYNC_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_sync_size(self) -> ICACHE_SYNC_SIZE {
        unsafe { <ICACHE_SYNC_SIZE>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_preload_ctrl(self) -> ICACHE_PRELOAD_CTRL {
        unsafe { <ICACHE_PRELOAD_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_preload_addr(self) -> ICACHE_PRELOAD_ADDR {
        unsafe { <ICACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_preload_size(self) -> ICACHE_PRELOAD_SIZE {
        unsafe { <ICACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_autoload_ctrl(self) -> ICACHE_AUTOLOAD_CTRL {
        unsafe { <ICACHE_AUTOLOAD_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_autoload_sct0_addr(self) -> ICACHE_AUTOLOAD_SCT0_ADDR {
        unsafe { <ICACHE_AUTOLOAD_SCT0_ADDR>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_autoload_sct0_size(self) -> ICACHE_AUTOLOAD_SCT0_SIZE {
        unsafe { <ICACHE_AUTOLOAD_SCT0_SIZE>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_autoload_sct1_addr(self) -> ICACHE_AUTOLOAD_SCT1_ADDR {
        unsafe { <ICACHE_AUTOLOAD_SCT1_ADDR>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_autoload_sct1_size(self) -> ICACHE_AUTOLOAD_SCT1_SIZE {
        unsafe { <ICACHE_AUTOLOAD_SCT1_SIZE>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn ibus_to_flash_start_vaddr(self) -> IBUS_TO_FLASH_START_VADDR {
        unsafe { <IBUS_TO_FLASH_START_VADDR>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn ibus_to_flash_end_vaddr(self) -> IBUS_TO_FLASH_END_VADDR {
        unsafe { <IBUS_TO_FLASH_END_VADDR>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - ******* Description ***********"]
    #[inline(always)]
    pub const fn dbus_to_flash_start_vaddr(self) -> DBUS_TO_FLASH_START_VADDR {
        unsafe { <DBUS_TO_FLASH_START_VADDR>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dbus_to_flash_end_vaddr(self) -> DBUS_TO_FLASH_END_VADDR {
        unsafe { <DBUS_TO_FLASH_END_VADDR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_acs_cnt_clr(self) -> CACHE_ACS_CNT_CLR {
        unsafe { <CACHE_ACS_CNT_CLR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn ibus_acs_miss_cnt(self) -> IBUS_ACS_MISS_CNT {
        unsafe { <IBUS_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - ******* Description ***********"]
    #[inline(always)]
    pub const fn ibus_acs_cnt(self) -> IBUS_ACS_CNT {
        unsafe { <IBUS_ACS_CNT>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dbus_acs_flash_miss_cnt(self) -> DBUS_ACS_FLASH_MISS_CNT {
        unsafe { <DBUS_ACS_FLASH_MISS_CNT>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dbus_acs_spiram_miss_cnt(self) -> DBUS_ACS_SPIRAM_MISS_CNT {
        unsafe { <DBUS_ACS_SPIRAM_MISS_CNT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dbus_acs_cnt(self) -> DBUS_ACS_CNT {
        unsafe { <DBUS_ACS_CNT>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_ilg_int_ena(self) -> CACHE_ILG_INT_ENA {
        unsafe { <CACHE_ILG_INT_ENA>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_ilg_int_clr(self) -> CACHE_ILG_INT_CLR {
        unsafe { <CACHE_ILG_INT_CLR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_ilg_int_st(self) -> CACHE_ILG_INT_ST {
        unsafe { <CACHE_ILG_INT_ST>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_acs_cache_int_ena(self) -> CORE0_ACS_CACHE_INT_ENA {
        unsafe { <CORE0_ACS_CACHE_INT_ENA>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_acs_cache_int_clr(self) -> CORE0_ACS_CACHE_INT_CLR {
        unsafe { <CORE0_ACS_CACHE_INT_CLR>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_acs_cache_int_st(self) -> CORE0_ACS_CACHE_INT_ST {
        unsafe { <CORE0_ACS_CACHE_INT_ST>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_acs_cache_int_ena(self) -> CORE1_ACS_CACHE_INT_ENA {
        unsafe { <CORE1_ACS_CACHE_INT_ENA>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_acs_cache_int_clr(self) -> CORE1_ACS_CACHE_INT_CLR {
        unsafe { <CORE1_ACS_CACHE_INT_CLR>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_acs_cache_int_st(self) -> CORE1_ACS_CACHE_INT_ST {
        unsafe { <CORE1_ACS_CACHE_INT_ST>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_dbus_reject_st(self) -> CORE0_DBUS_REJECT_ST {
        unsafe { <CORE0_DBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_dbus_reject_vaddr(self) -> CORE0_DBUS_REJECT_VADDR {
        unsafe { <CORE0_DBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_ibus_reject_st(self) -> CORE0_IBUS_REJECT_ST {
        unsafe { <CORE0_IBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - ******* Description ***********"]
    #[inline(always)]
    pub const fn core0_ibus_reject_vaddr(self) -> CORE0_IBUS_REJECT_VADDR {
        unsafe { <CORE0_IBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_dbus_reject_st(self) -> CORE1_DBUS_REJECT_ST {
        unsafe { <CORE1_DBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_dbus_reject_vaddr(self) -> CORE1_DBUS_REJECT_VADDR {
        unsafe { <CORE1_DBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_ibus_reject_st(self) -> CORE1_IBUS_REJECT_ST {
        unsafe { <CORE1_IBUS_REJECT_ST>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - ******* Description ***********"]
    #[inline(always)]
    pub const fn core1_ibus_reject_vaddr(self) -> CORE1_IBUS_REJECT_VADDR {
        unsafe { <CORE1_IBUS_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_mmu_fault_content(self) -> CACHE_MMU_FAULT_CONTENT {
        unsafe { <CACHE_MMU_FAULT_CONTENT>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_mmu_fault_vaddr(self) -> CACHE_MMU_FAULT_VADDR {
        unsafe { <CACHE_MMU_FAULT_VADDR>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_wrap_around_ctrl(self) -> CACHE_WRAP_AROUND_CTRL {
        unsafe { <CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_mmu_power_ctrl(self) -> CACHE_MMU_POWER_CTRL {
        unsafe { <CACHE_MMU_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_state(self) -> CACHE_STATE {
        unsafe { <CACHE_STATE>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_record_disable(
        self,
    ) -> CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE {
        unsafe {
            <CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE>::from_ptr(self.ptr.wrapping_add(308).cast())
        }
    }
    #[doc = "0x138 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_clk_force_on(self) -> CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON {
        unsafe { <CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_bridge_arbiter_ctrl(self) -> CACHE_BRIDGE_ARBITER_CTRL {
        unsafe { <CACHE_BRIDGE_ARBITER_CTRL>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_preload_int_ctrl(self) -> CACHE_PRELOAD_INT_CTRL {
        unsafe { <CACHE_PRELOAD_INT_CTRL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_sync_int_ctrl(self) -> CACHE_SYNC_INT_CTRL {
        unsafe { <CACHE_SYNC_INT_CTRL>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_mmu_owner(self) -> CACHE_MMU_OWNER {
        unsafe { <CACHE_MMU_OWNER>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_conf_misc(self) -> CACHE_CONF_MISC {
        unsafe { <CACHE_CONF_MISC>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_freeze(self) -> DCACHE_FREEZE {
        unsafe { <DCACHE_FREEZE>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_freeze(self) -> ICACHE_FREEZE {
        unsafe { <ICACHE_FREEZE>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - ******* Description ***********"]
    #[inline(always)]
    pub const fn icache_atomic_operate_ena(self) -> ICACHE_ATOMIC_OPERATE_ENA {
        unsafe { <ICACHE_ATOMIC_OPERATE_ENA>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - ******* Description ***********"]
    #[inline(always)]
    pub const fn dcache_atomic_operate_ena(self) -> DCACHE_ATOMIC_OPERATE_ENA {
        unsafe { <DCACHE_ATOMIC_OPERATE_ENA>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_request(self) -> CACHE_REQUEST {
        unsafe { <CACHE_REQUEST>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - ******* Description ***********"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x180 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_tag_object_ctrl(self) -> CACHE_TAG_OBJECT_CTRL {
        unsafe { <CACHE_TAG_OBJECT_CTRL>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_tag_way_object(self) -> CACHE_TAG_WAY_OBJECT {
        unsafe { <CACHE_TAG_WAY_OBJECT>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_vaddr(self) -> CACHE_VADDR {
        unsafe { <CACHE_VADDR>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - ******* Description ***********"]
    #[inline(always)]
    pub const fn cache_tag_content(self) -> CACHE_TAG_CONTENT {
        unsafe { <CACHE_TAG_CONTENT>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x3fc - ******* Description ***********"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_ctrl::R), [`W`](dcache_ctrl::W)."]
pub type DCACHE_CTRL = crate::Reg<dcache_ctrl::DCACHE_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x03`. Fields: [`R`](dcache_ctrl1::R), [`W`](dcache_ctrl1::W)."]
pub type DCACHE_CTRL1 = crate::Reg<dcache_ctrl1::DCACHE_CTRL1_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_ctrl1;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x05`. Fields: [`R`](dcache_tag_power_ctrl::R), [`W`](dcache_tag_power_ctrl::W)."]
pub type DCACHE_TAG_POWER_CTRL = crate::Reg<dcache_tag_power_ctrl::DCACHE_TAG_POWER_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_tag_power_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_ctrl::R), [`W`](dcache_prelock_ctrl::W)."]
pub type DCACHE_PRELOCK_CTRL = crate::Reg<dcache_prelock_ctrl::DCACHE_PRELOCK_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_prelock_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_sct0_addr::R), [`W`](dcache_prelock_sct0_addr::W)."]
pub type DCACHE_PRELOCK_SCT0_ADDR =
    crate::Reg<dcache_prelock_sct0_addr::DCACHE_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_prelock_sct0_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_sct1_addr::R), [`W`](dcache_prelock_sct1_addr::W)."]
pub type DCACHE_PRELOCK_SCT1_ADDR =
    crate::Reg<dcache_prelock_sct1_addr::DCACHE_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_prelock_sct1_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_prelock_sct_size::R), [`W`](dcache_prelock_sct_size::W)."]
pub type DCACHE_PRELOCK_SCT_SIZE =
    crate::Reg<dcache_prelock_sct_size::DCACHE_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_prelock_sct_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x04`. Fields: [`R`](dcache_lock_ctrl::R), [`W`](dcache_lock_ctrl::W)."]
pub type DCACHE_LOCK_CTRL = crate::Reg<dcache_lock_ctrl::DCACHE_LOCK_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_lock_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_lock_addr::R), [`W`](dcache_lock_addr::W)."]
pub type DCACHE_LOCK_ADDR = crate::Reg<dcache_lock_addr::DCACHE_LOCK_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_lock_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_lock_size::R), [`W`](dcache_lock_size::W)."]
pub type DCACHE_LOCK_SIZE = crate::Reg<dcache_lock_size::DCACHE_LOCK_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_lock_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](dcache_sync_ctrl::R), [`W`](dcache_sync_ctrl::W)."]
pub type DCACHE_SYNC_CTRL = crate::Reg<dcache_sync_ctrl::DCACHE_SYNC_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_sync_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_sync_addr::R), [`W`](dcache_sync_addr::W)."]
pub type DCACHE_SYNC_ADDR = crate::Reg<dcache_sync_addr::DCACHE_SYNC_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_sync_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_sync_size::R), [`W`](dcache_sync_size::W)."]
pub type DCACHE_SYNC_SIZE = crate::Reg<dcache_sync_size::DCACHE_SYNC_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_sync_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x02`. Fields: [`R`](dcache_occupy_ctrl::R), [`W`](dcache_occupy_ctrl::W)."]
pub type DCACHE_OCCUPY_CTRL = crate::Reg<dcache_occupy_ctrl::DCACHE_OCCUPY_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_occupy_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_occupy_addr::R), [`W`](dcache_occupy_addr::W)."]
pub type DCACHE_OCCUPY_ADDR = crate::Reg<dcache_occupy_addr::DCACHE_OCCUPY_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_occupy_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_occupy_size::R), [`W`](dcache_occupy_size::W)."]
pub type DCACHE_OCCUPY_SIZE = crate::Reg<dcache_occupy_size::DCACHE_OCCUPY_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_occupy_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x02`. Fields: [`R`](dcache_preload_ctrl::R), [`W`](dcache_preload_ctrl::W)."]
pub type DCACHE_PRELOAD_CTRL = crate::Reg<dcache_preload_ctrl::DCACHE_PRELOAD_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_preload_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_preload_addr::R), [`W`](dcache_preload_addr::W)."]
pub type DCACHE_PRELOAD_ADDR = crate::Reg<dcache_preload_addr::DCACHE_PRELOAD_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_preload_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_preload_size::R), [`W`](dcache_preload_size::W)."]
pub type DCACHE_PRELOAD_SIZE = crate::Reg<dcache_preload_size::DCACHE_PRELOAD_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_preload_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x08`. Fields: [`R`](dcache_autoload_ctrl::R), [`W`](dcache_autoload_ctrl::W)."]
pub type DCACHE_AUTOLOAD_CTRL = crate::Reg<dcache_autoload_ctrl::DCACHE_AUTOLOAD_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_autoload_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_autoload_sct0_addr::R), [`W`](dcache_autoload_sct0_addr::W)."]
pub type DCACHE_AUTOLOAD_SCT0_ADDR =
    crate::Reg<dcache_autoload_sct0_addr::DCACHE_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_autoload_sct0_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_autoload_sct0_size::R), [`W`](dcache_autoload_sct0_size::W)."]
pub type DCACHE_AUTOLOAD_SCT0_SIZE =
    crate::Reg<dcache_autoload_sct0_size::DCACHE_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_autoload_sct0_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_autoload_sct1_addr::R), [`W`](dcache_autoload_sct1_addr::W)."]
pub type DCACHE_AUTOLOAD_SCT1_ADDR =
    crate::Reg<dcache_autoload_sct1_addr::DCACHE_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_autoload_sct1_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dcache_autoload_sct1_size::R), [`W`](dcache_autoload_sct1_size::W)."]
pub type DCACHE_AUTOLOAD_SCT1_SIZE =
    crate::Reg<dcache_autoload_sct1_size::DCACHE_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_autoload_sct1_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_ctrl::R), [`W`](icache_ctrl::W)."]
pub type ICACHE_CTRL = crate::Reg<icache_ctrl::ICACHE_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x03`. Fields: [`R`](icache_ctrl1::R), [`W`](icache_ctrl1::W)."]
pub type ICACHE_CTRL1 = crate::Reg<icache_ctrl1::ICACHE_CTRL1_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_ctrl1;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x05`. Fields: [`R`](icache_tag_power_ctrl::R), [`W`](icache_tag_power_ctrl::W)."]
pub type ICACHE_TAG_POWER_CTRL = crate::Reg<icache_tag_power_ctrl::ICACHE_TAG_POWER_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_tag_power_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_prelock_ctrl::R), [`W`](icache_prelock_ctrl::W)."]
pub type ICACHE_PRELOCK_CTRL = crate::Reg<icache_prelock_ctrl::ICACHE_PRELOCK_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_prelock_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_prelock_sct0_addr::R), [`W`](icache_prelock_sct0_addr::W)."]
pub type ICACHE_PRELOCK_SCT0_ADDR =
    crate::Reg<icache_prelock_sct0_addr::ICACHE_PRELOCK_SCT0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_prelock_sct0_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_prelock_sct1_addr::R), [`W`](icache_prelock_sct1_addr::W)."]
pub type ICACHE_PRELOCK_SCT1_ADDR =
    crate::Reg<icache_prelock_sct1_addr::ICACHE_PRELOCK_SCT1_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_prelock_sct1_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_prelock_sct_size::R), [`W`](icache_prelock_sct_size::W)."]
pub type ICACHE_PRELOCK_SCT_SIZE =
    crate::Reg<icache_prelock_sct_size::ICACHE_PRELOCK_SCT_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_prelock_sct_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x04`. Fields: [`R`](icache_lock_ctrl::R), [`W`](icache_lock_ctrl::W)."]
pub type ICACHE_LOCK_CTRL = crate::Reg<icache_lock_ctrl::ICACHE_LOCK_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_lock_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_lock_addr::R), [`W`](icache_lock_addr::W)."]
pub type ICACHE_LOCK_ADDR = crate::Reg<icache_lock_addr::ICACHE_LOCK_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_lock_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_lock_size::R), [`W`](icache_lock_size::W)."]
pub type ICACHE_LOCK_SIZE = crate::Reg<icache_lock_size::ICACHE_LOCK_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_lock_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](icache_sync_ctrl::R), [`W`](icache_sync_ctrl::W)."]
pub type ICACHE_SYNC_CTRL = crate::Reg<icache_sync_ctrl::ICACHE_SYNC_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_sync_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_sync_addr::R), [`W`](icache_sync_addr::W)."]
pub type ICACHE_SYNC_ADDR = crate::Reg<icache_sync_addr::ICACHE_SYNC_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_sync_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_sync_size::R), [`W`](icache_sync_size::W)."]
pub type ICACHE_SYNC_SIZE = crate::Reg<icache_sync_size::ICACHE_SYNC_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_sync_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x02`. Fields: [`R`](icache_preload_ctrl::R), [`W`](icache_preload_ctrl::W)."]
pub type ICACHE_PRELOAD_CTRL = crate::Reg<icache_preload_ctrl::ICACHE_PRELOAD_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_preload_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_preload_addr::R), [`W`](icache_preload_addr::W)."]
pub type ICACHE_PRELOAD_ADDR = crate::Reg<icache_preload_addr::ICACHE_PRELOAD_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_preload_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_preload_size::R), [`W`](icache_preload_size::W)."]
pub type ICACHE_PRELOAD_SIZE = crate::Reg<icache_preload_size::ICACHE_PRELOAD_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_preload_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x08`. Fields: [`R`](icache_autoload_ctrl::R), [`W`](icache_autoload_ctrl::W)."]
pub type ICACHE_AUTOLOAD_CTRL = crate::Reg<icache_autoload_ctrl::ICACHE_AUTOLOAD_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_autoload_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_autoload_sct0_addr::R), [`W`](icache_autoload_sct0_addr::W)."]
pub type ICACHE_AUTOLOAD_SCT0_ADDR =
    crate::Reg<icache_autoload_sct0_addr::ICACHE_AUTOLOAD_SCT0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_autoload_sct0_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_autoload_sct0_size::R), [`W`](icache_autoload_sct0_size::W)."]
pub type ICACHE_AUTOLOAD_SCT0_SIZE =
    crate::Reg<icache_autoload_sct0_size::ICACHE_AUTOLOAD_SCT0_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_autoload_sct0_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_autoload_sct1_addr::R), [`W`](icache_autoload_sct1_addr::W)."]
pub type ICACHE_AUTOLOAD_SCT1_ADDR =
    crate::Reg<icache_autoload_sct1_addr::ICACHE_AUTOLOAD_SCT1_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_autoload_sct1_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](icache_autoload_sct1_size::R), [`W`](icache_autoload_sct1_size::W)."]
pub type ICACHE_AUTOLOAD_SCT1_SIZE =
    crate::Reg<icache_autoload_sct1_size::ICACHE_AUTOLOAD_SCT1_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_autoload_sct1_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x4400_0000`. Fields: [`R`](ibus_to_flash_start_vaddr::R), [`W`](ibus_to_flash_start_vaddr::W)."]
pub type IBUS_TO_FLASH_START_VADDR =
    crate::Reg<ibus_to_flash_start_vaddr::IBUS_TO_FLASH_START_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod ibus_to_flash_start_vaddr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x47ff_ffff`. Fields: [`R`](ibus_to_flash_end_vaddr::R), [`W`](ibus_to_flash_end_vaddr::W)."]
pub type IBUS_TO_FLASH_END_VADDR =
    crate::Reg<ibus_to_flash_end_vaddr::IBUS_TO_FLASH_END_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod ibus_to_flash_end_vaddr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dbus_to_flash_start_vaddr::R), [`W`](dbus_to_flash_start_vaddr::W)."]
pub type DBUS_TO_FLASH_START_VADDR =
    crate::Reg<dbus_to_flash_start_vaddr::DBUS_TO_FLASH_START_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dbus_to_flash_start_vaddr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](dbus_to_flash_end_vaddr::R), [`W`](dbus_to_flash_end_vaddr::W)."]
pub type DBUS_TO_FLASH_END_VADDR =
    crate::Reg<dbus_to_flash_end_vaddr::DBUS_TO_FLASH_END_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod dbus_to_flash_end_vaddr;
#[doc = "******* Description ***********\n\nWrite-only, reset value `0`. Fields: [`W`](cache_acs_cnt_clr::W)."]
pub type CACHE_ACS_CNT_CLR = crate::Reg<cache_acs_cnt_clr::CACHE_ACS_CNT_CLR_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_acs_cnt_clr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](ibus_acs_miss_cnt::R)."]
pub type IBUS_ACS_MISS_CNT = crate::Reg<ibus_acs_miss_cnt::IBUS_ACS_MISS_CNT_SPEC>;
#[doc = "******* Description ***********"]
pub mod ibus_acs_miss_cnt;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](ibus_acs_cnt::R)."]
pub type IBUS_ACS_CNT = crate::Reg<ibus_acs_cnt::IBUS_ACS_CNT_SPEC>;
#[doc = "******* Description ***********"]
pub mod ibus_acs_cnt;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](dbus_acs_flash_miss_cnt::R)."]
pub type DBUS_ACS_FLASH_MISS_CNT =
    crate::Reg<dbus_acs_flash_miss_cnt::DBUS_ACS_FLASH_MISS_CNT_SPEC>;
#[doc = "******* Description ***********"]
pub mod dbus_acs_flash_miss_cnt;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](dbus_acs_spiram_miss_cnt::R)."]
pub type DBUS_ACS_SPIRAM_MISS_CNT =
    crate::Reg<dbus_acs_spiram_miss_cnt::DBUS_ACS_SPIRAM_MISS_CNT_SPEC>;
#[doc = "******* Description ***********"]
pub mod dbus_acs_spiram_miss_cnt;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](dbus_acs_cnt::R)."]
pub type DBUS_ACS_CNT = crate::Reg<dbus_acs_cnt::DBUS_ACS_CNT_SPEC>;
#[doc = "******* Description ***********"]
pub mod dbus_acs_cnt;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_ilg_int_ena::R), [`W`](cache_ilg_int_ena::W)."]
pub type CACHE_ILG_INT_ENA = crate::Reg<cache_ilg_int_ena::CACHE_ILG_INT_ENA_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_ilg_int_ena;
#[doc = "******* Description ***********\n\nWrite-only, reset value `0`. Fields: [`W`](cache_ilg_int_clr::W)."]
pub type CACHE_ILG_INT_CLR = crate::Reg<cache_ilg_int_clr::CACHE_ILG_INT_CLR_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_ilg_int_clr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](cache_ilg_int_st::R)."]
pub type CACHE_ILG_INT_ST = crate::Reg<cache_ilg_int_st::CACHE_ILG_INT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_ilg_int_st;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](core0_acs_cache_int_ena::R), [`W`](core0_acs_cache_int_ena::W)."]
pub type CORE0_ACS_CACHE_INT_ENA =
    crate::Reg<core0_acs_cache_int_ena::CORE0_ACS_CACHE_INT_ENA_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_acs_cache_int_ena;
#[doc = "******* Description ***********\n\nWrite-only, reset value `0`. Fields: [`W`](core0_acs_cache_int_clr::W)."]
pub type CORE0_ACS_CACHE_INT_CLR =
    crate::Reg<core0_acs_cache_int_clr::CORE0_ACS_CACHE_INT_CLR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_acs_cache_int_clr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core0_acs_cache_int_st::R)."]
pub type CORE0_ACS_CACHE_INT_ST = crate::Reg<core0_acs_cache_int_st::CORE0_ACS_CACHE_INT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_acs_cache_int_st;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](core1_acs_cache_int_ena::R), [`W`](core1_acs_cache_int_ena::W)."]
pub type CORE1_ACS_CACHE_INT_ENA =
    crate::Reg<core1_acs_cache_int_ena::CORE1_ACS_CACHE_INT_ENA_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_acs_cache_int_ena;
#[doc = "******* Description ***********\n\nWrite-only, reset value `0`. Fields: [`W`](core1_acs_cache_int_clr::W)."]
pub type CORE1_ACS_CACHE_INT_CLR =
    crate::Reg<core1_acs_cache_int_clr::CORE1_ACS_CACHE_INT_CLR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_acs_cache_int_clr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core1_acs_cache_int_st::R)."]
pub type CORE1_ACS_CACHE_INT_ST = crate::Reg<core1_acs_cache_int_st::CORE1_ACS_CACHE_INT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_acs_cache_int_st;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core0_dbus_reject_st::R)."]
pub type CORE0_DBUS_REJECT_ST = crate::Reg<core0_dbus_reject_st::CORE0_DBUS_REJECT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_dbus_reject_st;
#[doc = "******* Description ***********\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core0_dbus_reject_vaddr::R)."]
pub type CORE0_DBUS_REJECT_VADDR =
    crate::Reg<core0_dbus_reject_vaddr::CORE0_DBUS_REJECT_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_dbus_reject_vaddr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core0_ibus_reject_st::R)."]
pub type CORE0_IBUS_REJECT_ST = crate::Reg<core0_ibus_reject_st::CORE0_IBUS_REJECT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_ibus_reject_st;
#[doc = "******* Description ***********\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core0_ibus_reject_vaddr::R)."]
pub type CORE0_IBUS_REJECT_VADDR =
    crate::Reg<core0_ibus_reject_vaddr::CORE0_IBUS_REJECT_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core0_ibus_reject_vaddr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core1_dbus_reject_st::R)."]
pub type CORE1_DBUS_REJECT_ST = crate::Reg<core1_dbus_reject_st::CORE1_DBUS_REJECT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_dbus_reject_st;
#[doc = "******* Description ***********\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core1_dbus_reject_vaddr::R)."]
pub type CORE1_DBUS_REJECT_VADDR =
    crate::Reg<core1_dbus_reject_vaddr::CORE1_DBUS_REJECT_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_dbus_reject_vaddr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](core1_ibus_reject_st::R)."]
pub type CORE1_IBUS_REJECT_ST = crate::Reg<core1_ibus_reject_st::CORE1_IBUS_REJECT_ST_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_ibus_reject_st;
#[doc = "******* Description ***********\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core1_ibus_reject_vaddr::R)."]
pub type CORE1_IBUS_REJECT_VADDR =
    crate::Reg<core1_ibus_reject_vaddr::CORE1_IBUS_REJECT_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod core1_ibus_reject_vaddr;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](cache_mmu_fault_content::R)."]
pub type CACHE_MMU_FAULT_CONTENT =
    crate::Reg<cache_mmu_fault_content::CACHE_MMU_FAULT_CONTENT_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_mmu_fault_content;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](cache_mmu_fault_vaddr::R)."]
pub type CACHE_MMU_FAULT_VADDR = crate::Reg<cache_mmu_fault_vaddr::CACHE_MMU_FAULT_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_mmu_fault_vaddr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_wrap_around_ctrl::R), [`W`](cache_wrap_around_ctrl::W)."]
pub type CACHE_WRAP_AROUND_CTRL = crate::Reg<cache_wrap_around_ctrl::CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_wrap_around_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x05`. Fields: [`R`](cache_mmu_power_ctrl::R), [`W`](cache_mmu_power_ctrl::W)."]
pub type CACHE_MMU_POWER_CTRL = crate::Reg<cache_mmu_power_ctrl::CACHE_MMU_POWER_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_mmu_power_ctrl;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](cache_state::R)."]
pub type CACHE_STATE = crate::Reg<cache_state::CACHE_STATE_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_state;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_encrypt_decrypt_record_disable::R), [`W`](cache_encrypt_decrypt_record_disable::W)."]
pub type CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE =
    crate::Reg<cache_encrypt_decrypt_record_disable::CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_encrypt_decrypt_record_disable;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_encrypt_decrypt_clk_force_on::R), [`W`](cache_encrypt_decrypt_clk_force_on::W)."]
pub type CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON =
    crate::Reg<cache_encrypt_decrypt_clk_force_on::CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_encrypt_decrypt_clk_force_on;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_bridge_arbiter_ctrl::R), [`W`](cache_bridge_arbiter_ctrl::W)."]
pub type CACHE_BRIDGE_ARBITER_CTRL =
    crate::Reg<cache_bridge_arbiter_ctrl::CACHE_BRIDGE_ARBITER_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_bridge_arbiter_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_preload_int_ctrl::R), [`W`](cache_preload_int_ctrl::W)."]
pub type CACHE_PRELOAD_INT_CTRL = crate::Reg<cache_preload_int_ctrl::CACHE_PRELOAD_INT_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_preload_int_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_int_ctrl::R), [`W`](cache_sync_int_ctrl::W)."]
pub type CACHE_SYNC_INT_CTRL = crate::Reg<cache_sync_int_ctrl::CACHE_SYNC_INT_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_sync_int_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_mmu_owner::R), [`W`](cache_mmu_owner::W)."]
pub type CACHE_MMU_OWNER = crate::Reg<cache_mmu_owner::CACHE_MMU_OWNER_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_mmu_owner;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_conf_misc::R), [`W`](cache_conf_misc::W)."]
pub type CACHE_CONF_MISC = crate::Reg<cache_conf_misc::CACHE_CONF_MISC_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_conf_misc;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x04`. Fields: [`R`](dcache_freeze::R), [`W`](dcache_freeze::W)."]
pub type DCACHE_FREEZE = crate::Reg<dcache_freeze::DCACHE_FREEZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_freeze;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x04`. Fields: [`R`](icache_freeze::R), [`W`](icache_freeze::W)."]
pub type ICACHE_FREEZE = crate::Reg<icache_freeze::ICACHE_FREEZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_freeze;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](icache_atomic_operate_ena::R), [`W`](icache_atomic_operate_ena::W)."]
pub type ICACHE_ATOMIC_OPERATE_ENA =
    crate::Reg<icache_atomic_operate_ena::ICACHE_ATOMIC_OPERATE_ENA_SPEC>;
#[doc = "******* Description ***********"]
pub mod icache_atomic_operate_ena;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](dcache_atomic_operate_ena::R), [`W`](dcache_atomic_operate_ena::W)."]
pub type DCACHE_ATOMIC_OPERATE_ENA =
    crate::Reg<dcache_atomic_operate_ena::DCACHE_ATOMIC_OPERATE_ENA_SPEC>;
#[doc = "******* Description ***********"]
pub mod dcache_atomic_operate_ena;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_request::R), [`W`](cache_request::W)."]
pub type CACHE_REQUEST = crate::Reg<cache_request::CACHE_REQUEST_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_request;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "******* Description ***********"]
pub mod clock_gate;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_object_ctrl::R), [`W`](cache_tag_object_ctrl::W)."]
pub type CACHE_TAG_OBJECT_CTRL = crate::Reg<cache_tag_object_ctrl::CACHE_TAG_OBJECT_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_tag_object_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_way_object::R), [`W`](cache_tag_way_object::W)."]
pub type CACHE_TAG_WAY_OBJECT = crate::Reg<cache_tag_way_object::CACHE_TAG_WAY_OBJECT_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_tag_way_object;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_vaddr::R), [`W`](cache_vaddr::W)."]
pub type CACHE_VADDR = crate::Reg<cache_vaddr::CACHE_VADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_vaddr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_content::R), [`W`](cache_tag_content::W)."]
pub type CACHE_TAG_CONTENT = crate::Reg<cache_tag_content::CACHE_TAG_CONTENT_SPEC>;
#[doc = "******* Description ***********"]
pub mod cache_tag_content;
pub use crate::aes::{date, DATE};
