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
    #[doc = "0x00 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_ctrl(self) -> PRO_DCACHE_CTRL {
        unsafe { <PRO_DCACHE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_ctrl1(self) -> PRO_DCACHE_CTRL1 {
        unsafe { <PRO_DCACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_tag_power_ctrl(self) -> PRO_DCACHE_TAG_POWER_CTRL {
        unsafe { <PRO_DCACHE_TAG_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - register description"]
    #[inline(always)]
    pub const fn pro_dcache_lock0_addr(self) -> PRO_DCACHE_LOCK0_ADDR {
        unsafe { <PRO_DCACHE_LOCK0_ADDR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_lock0_size(self) -> PRO_DCACHE_LOCK0_SIZE {
        unsafe { <PRO_DCACHE_LOCK0_SIZE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_lock1_addr(self) -> PRO_DCACHE_LOCK1_ADDR {
        unsafe { <PRO_DCACHE_LOCK1_ADDR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_lock1_size(self) -> PRO_DCACHE_LOCK1_SIZE {
        unsafe { <PRO_DCACHE_LOCK1_SIZE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - register description"]
    #[inline(always)]
    pub const fn pro_dcache_mem_sync0(self) -> PRO_DCACHE_MEM_SYNC0 {
        unsafe { <PRO_DCACHE_MEM_SYNC0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_mem_sync1(self) -> PRO_DCACHE_MEM_SYNC1 {
        unsafe { <PRO_DCACHE_MEM_SYNC1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_preload_addr(self) -> PRO_DCACHE_PRELOAD_ADDR {
        unsafe { <PRO_DCACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_preload_size(self) -> PRO_DCACHE_PRELOAD_SIZE {
        unsafe { <PRO_DCACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - register description"]
    #[inline(always)]
    pub const fn pro_dcache_autoload_cfg(self) -> PRO_DCACHE_AUTOLOAD_CFG {
        unsafe { <PRO_DCACHE_AUTOLOAD_CFG>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_autoload_section0_addr(self) -> PRO_DCACHE_AUTOLOAD_SECTION0_ADDR {
        unsafe { <PRO_DCACHE_AUTOLOAD_SECTION0_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_autoload_section0_size(self) -> PRO_DCACHE_AUTOLOAD_SECTION0_SIZE {
        unsafe { <PRO_DCACHE_AUTOLOAD_SECTION0_SIZE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_autoload_section1_addr(self) -> PRO_DCACHE_AUTOLOAD_SECTION1_ADDR {
        unsafe { <PRO_DCACHE_AUTOLOAD_SECTION1_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - register description"]
    #[inline(always)]
    pub const fn pro_dcache_autoload_section1_size(self) -> PRO_DCACHE_AUTOLOAD_SECTION1_SIZE {
        unsafe { <PRO_DCACHE_AUTOLOAD_SECTION1_SIZE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - register description"]
    #[inline(always)]
    pub const fn pro_icache_ctrl(self) -> PRO_ICACHE_CTRL {
        unsafe { <PRO_ICACHE_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - register description"]
    #[inline(always)]
    pub const fn pro_icache_ctrl1(self) -> PRO_ICACHE_CTRL1 {
        unsafe { <PRO_ICACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - register description"]
    #[inline(always)]
    pub const fn pro_icache_tag_power_ctrl(self) -> PRO_ICACHE_TAG_POWER_CTRL {
        unsafe { <PRO_ICACHE_TAG_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - register description"]
    #[inline(always)]
    pub const fn pro_icache_lock0_addr(self) -> PRO_ICACHE_LOCK0_ADDR {
        unsafe { <PRO_ICACHE_LOCK0_ADDR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - register description"]
    #[inline(always)]
    pub const fn pro_icache_lock0_size(self) -> PRO_ICACHE_LOCK0_SIZE {
        unsafe { <PRO_ICACHE_LOCK0_SIZE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - register description"]
    #[inline(always)]
    pub const fn pro_icache_lock1_addr(self) -> PRO_ICACHE_LOCK1_ADDR {
        unsafe { <PRO_ICACHE_LOCK1_ADDR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - register description"]
    #[inline(always)]
    pub const fn pro_icache_lock1_size(self) -> PRO_ICACHE_LOCK1_SIZE {
        unsafe { <PRO_ICACHE_LOCK1_SIZE>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - register description"]
    #[inline(always)]
    pub const fn pro_icache_mem_sync0(self) -> PRO_ICACHE_MEM_SYNC0 {
        unsafe { <PRO_ICACHE_MEM_SYNC0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - register description"]
    #[inline(always)]
    pub const fn pro_icache_mem_sync1(self) -> PRO_ICACHE_MEM_SYNC1 {
        unsafe { <PRO_ICACHE_MEM_SYNC1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - register description"]
    #[inline(always)]
    pub const fn pro_icache_preload_addr(self) -> PRO_ICACHE_PRELOAD_ADDR {
        unsafe { <PRO_ICACHE_PRELOAD_ADDR>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - register description"]
    #[inline(always)]
    pub const fn pro_icache_preload_size(self) -> PRO_ICACHE_PRELOAD_SIZE {
        unsafe { <PRO_ICACHE_PRELOAD_SIZE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - register description"]
    #[inline(always)]
    pub const fn pro_icache_autoload_cfg(self) -> PRO_ICACHE_AUTOLOAD_CFG {
        unsafe { <PRO_ICACHE_AUTOLOAD_CFG>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - register description"]
    #[inline(always)]
    pub const fn pro_icache_autoload_section0_addr(self) -> PRO_ICACHE_AUTOLOAD_SECTION0_ADDR {
        unsafe { <PRO_ICACHE_AUTOLOAD_SECTION0_ADDR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - register description"]
    #[inline(always)]
    pub const fn pro_icache_autoload_section0_size(self) -> PRO_ICACHE_AUTOLOAD_SECTION0_SIZE {
        unsafe { <PRO_ICACHE_AUTOLOAD_SECTION0_SIZE>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - register description"]
    #[inline(always)]
    pub const fn pro_icache_autoload_section1_addr(self) -> PRO_ICACHE_AUTOLOAD_SECTION1_ADDR {
        unsafe { <PRO_ICACHE_AUTOLOAD_SECTION1_ADDR>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - register description"]
    #[inline(always)]
    pub const fn pro_icache_autoload_section1_size(self) -> PRO_ICACHE_AUTOLOAD_SECTION1_SIZE {
        unsafe { <PRO_ICACHE_AUTOLOAD_SECTION1_SIZE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - register description"]
    #[inline(always)]
    pub const fn ic_preload_cnt(self) -> IC_PRELOAD_CNT {
        unsafe { <IC_PRELOAD_CNT>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - register description"]
    #[inline(always)]
    pub const fn ic_preload_miss_cnt(self) -> IC_PRELOAD_MISS_CNT {
        unsafe { <IC_PRELOAD_MISS_CNT>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - register description"]
    #[inline(always)]
    pub const fn ibus2_abandon_cnt(self) -> IBUS2_ABANDON_CNT {
        unsafe { <IBUS2_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - register description"]
    #[inline(always)]
    pub const fn ibus1_abandon_cnt(self) -> IBUS1_ABANDON_CNT {
        unsafe { <IBUS1_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - register description"]
    #[inline(always)]
    pub const fn ibus0_abandon_cnt(self) -> IBUS0_ABANDON_CNT {
        unsafe { <IBUS0_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - register description"]
    #[inline(always)]
    pub const fn ibus2_acs_miss_cnt(self) -> IBUS2_ACS_MISS_CNT {
        unsafe { <IBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - register description"]
    #[inline(always)]
    pub const fn ibus1_acs_miss_cnt(self) -> IBUS1_ACS_MISS_CNT {
        unsafe { <IBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - register description"]
    #[inline(always)]
    pub const fn ibus0_acs_miss_cnt(self) -> IBUS0_ACS_MISS_CNT {
        unsafe { <IBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - register description"]
    #[inline(always)]
    pub const fn ibus2_acs_cnt(self) -> IBUS2_ACS_CNT {
        unsafe { <IBUS2_ACS_CNT>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - register description"]
    #[inline(always)]
    pub const fn ibus1_acs_cnt(self) -> IBUS1_ACS_CNT {
        unsafe { <IBUS1_ACS_CNT>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - register description"]
    #[inline(always)]
    pub const fn ibus0_acs_cnt(self) -> IBUS0_ACS_CNT {
        unsafe { <IBUS0_ACS_CNT>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - register description"]
    #[inline(always)]
    pub const fn dc_preload_cnt(self) -> DC_PRELOAD_CNT {
        unsafe { <DC_PRELOAD_CNT>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - register description"]
    #[inline(always)]
    pub const fn dc_preload_evict_cnt(self) -> DC_PRELOAD_EVICT_CNT {
        unsafe { <DC_PRELOAD_EVICT_CNT>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - register description"]
    #[inline(always)]
    pub const fn dc_preload_miss_cnt(self) -> DC_PRELOAD_MISS_CNT {
        unsafe { <DC_PRELOAD_MISS_CNT>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - register description"]
    #[inline(always)]
    pub const fn dbus2_abandon_cnt(self) -> DBUS2_ABANDON_CNT {
        unsafe { <DBUS2_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - register description"]
    #[inline(always)]
    pub const fn dbus1_abandon_cnt(self) -> DBUS1_ABANDON_CNT {
        unsafe { <DBUS1_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - register description"]
    #[inline(always)]
    pub const fn dbus0_abandon_cnt(self) -> DBUS0_ABANDON_CNT {
        unsafe { <DBUS0_ABANDON_CNT>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - register description"]
    #[inline(always)]
    pub const fn dbus2_acs_wb_cnt(self) -> DBUS2_ACS_WB_CNT {
        unsafe { <DBUS2_ACS_WB_CNT>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - register description"]
    #[inline(always)]
    pub const fn dbus1_acs_wb_cnt(self) -> DBUS1_ACS_WB_CNT {
        unsafe { <DBUS1_ACS_WB_CNT>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - register description"]
    #[inline(always)]
    pub const fn dbus0_acs_wb_cnt(self) -> DBUS0_ACS_WB_CNT {
        unsafe { <DBUS0_ACS_WB_CNT>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - register description"]
    #[inline(always)]
    pub const fn dbus2_acs_miss_cnt(self) -> DBUS2_ACS_MISS_CNT {
        unsafe { <DBUS2_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - register description"]
    #[inline(always)]
    pub const fn dbus1_acs_miss_cnt(self) -> DBUS1_ACS_MISS_CNT {
        unsafe { <DBUS1_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - register description"]
    #[inline(always)]
    pub const fn dbus0_acs_miss_cnt(self) -> DBUS0_ACS_MISS_CNT {
        unsafe { <DBUS0_ACS_MISS_CNT>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - register description"]
    #[inline(always)]
    pub const fn dbus2_acs_cnt(self) -> DBUS2_ACS_CNT {
        unsafe { <DBUS2_ACS_CNT>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - register description"]
    #[inline(always)]
    pub const fn dbus1_acs_cnt(self) -> DBUS1_ACS_CNT {
        unsafe { <DBUS1_ACS_CNT>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - register description"]
    #[inline(always)]
    pub const fn dbus0_acs_cnt(self) -> DBUS0_ACS_CNT {
        unsafe { <DBUS0_ACS_CNT>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - register description"]
    #[inline(always)]
    pub const fn cache_dbg_int_ena(self) -> CACHE_DBG_INT_ENA {
        unsafe { <CACHE_DBG_INT_ENA>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - register description"]
    #[inline(always)]
    pub const fn cache_dbg_int_clr(self) -> CACHE_DBG_INT_CLR {
        unsafe { <CACHE_DBG_INT_CLR>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - register description"]
    #[inline(always)]
    pub const fn cache_dbg_status0(self) -> CACHE_DBG_STATUS0 {
        unsafe { <CACHE_DBG_STATUS0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - register description"]
    #[inline(always)]
    pub const fn cache_dbg_status1(self) -> CACHE_DBG_STATUS1 {
        unsafe { <CACHE_DBG_STATUS1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - register description"]
    #[inline(always)]
    pub const fn pro_cache_acs_cnt_clr(self) -> PRO_CACHE_ACS_CNT_CLR {
        unsafe { <PRO_CACHE_ACS_CNT_CLR>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - register description"]
    #[inline(always)]
    pub const fn pro_dcache_reject_st(self) -> PRO_DCACHE_REJECT_ST {
        unsafe { <PRO_DCACHE_REJECT_ST>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - register description"]
    #[inline(always)]
    pub const fn pro_dcache_reject_vaddr(self) -> PRO_DCACHE_REJECT_VADDR {
        unsafe { <PRO_DCACHE_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - register description"]
    #[inline(always)]
    pub const fn pro_icache_reject_st(self) -> PRO_ICACHE_REJECT_ST {
        unsafe { <PRO_ICACHE_REJECT_ST>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - register description"]
    #[inline(always)]
    pub const fn pro_icache_reject_vaddr(self) -> PRO_ICACHE_REJECT_VADDR {
        unsafe { <PRO_ICACHE_REJECT_VADDR>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - register description"]
    #[inline(always)]
    pub const fn pro_cache_mmu_fault_content(self) -> PRO_CACHE_MMU_FAULT_CONTENT {
        unsafe { <PRO_CACHE_MMU_FAULT_CONTENT>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - register description"]
    #[inline(always)]
    pub const fn pro_cache_mmu_fault_vaddr(self) -> PRO_CACHE_MMU_FAULT_VADDR {
        unsafe { <PRO_CACHE_MMU_FAULT_VADDR>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - register description"]
    #[inline(always)]
    pub const fn pro_cache_wrap_around_ctrl(self) -> PRO_CACHE_WRAP_AROUND_CTRL {
        unsafe { <PRO_CACHE_WRAP_AROUND_CTRL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - register description"]
    #[inline(always)]
    pub const fn pro_cache_mmu_power_ctrl(self) -> PRO_CACHE_MMU_POWER_CTRL {
        unsafe { <PRO_CACHE_MMU_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - register description"]
    #[inline(always)]
    pub const fn pro_cache_state(self) -> PRO_CACHE_STATE {
        unsafe { <PRO_CACHE_STATE>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - register description"]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_record_disable(
        self,
    ) -> CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE {
        unsafe {
            <CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE>::from_ptr(self.ptr.wrapping_add(288).cast())
        }
    }
    #[doc = "0x124 - register description"]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_clk_force_on(self) -> CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON {
        unsafe { <CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - register description"]
    #[inline(always)]
    pub const fn cache_bridge_arbiter_ctrl(self) -> CACHE_BRIDGE_ARBITER_CTRL {
        unsafe { <CACHE_BRIDGE_ARBITER_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - register description"]
    #[inline(always)]
    pub const fn cache_preload_int_ctrl(self) -> CACHE_PRELOAD_INT_CTRL {
        unsafe { <CACHE_PRELOAD_INT_CTRL>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - register description"]
    #[inline(always)]
    pub const fn cache_sync_int_ctrl(self) -> CACHE_SYNC_INT_CTRL {
        unsafe { <CACHE_SYNC_INT_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - register description"]
    #[inline(always)]
    pub const fn cache_conf_misc(self) -> CACHE_CONF_MISC {
        unsafe { <CACHE_CONF_MISC>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x3fc - register description"]
    #[inline(always)]
    pub const fn pro_extmem_reg_date(self) -> PRO_EXTMEM_REG_DATE {
        unsafe { <PRO_EXTMEM_REG_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "register description\n\nRead-write, reset value `0x0100`. Fields: [`R`](pro_dcache_ctrl::R), [`W`](pro_dcache_ctrl::W)."]
pub type PRO_DCACHE_CTRL = crate::Reg<pro_dcache_ctrl::PRO_DCACHE_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_ctrl;
#[doc = "register description\n\nRead-write, reset value `0x07`. Fields: [`R`](pro_dcache_ctrl1::R), [`W`](pro_dcache_ctrl1::W)."]
pub type PRO_DCACHE_CTRL1 = crate::Reg<pro_dcache_ctrl1::PRO_DCACHE_CTRL1_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_ctrl1;
#[doc = "register description\n\nRead-write, reset value `0x05`. Fields: [`R`](pro_dcache_tag_power_ctrl::R), [`W`](pro_dcache_tag_power_ctrl::W)."]
pub type PRO_DCACHE_TAG_POWER_CTRL =
    crate::Reg<pro_dcache_tag_power_ctrl::PRO_DCACHE_TAG_POWER_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_tag_power_ctrl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_lock0_addr::R), [`W`](pro_dcache_lock0_addr::W)."]
pub type PRO_DCACHE_LOCK0_ADDR = crate::Reg<pro_dcache_lock0_addr::PRO_DCACHE_LOCK0_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_lock0_addr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_lock0_size::R), [`W`](pro_dcache_lock0_size::W)."]
pub type PRO_DCACHE_LOCK0_SIZE = crate::Reg<pro_dcache_lock0_size::PRO_DCACHE_LOCK0_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_lock0_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_lock1_addr::R), [`W`](pro_dcache_lock1_addr::W)."]
pub type PRO_DCACHE_LOCK1_ADDR = crate::Reg<pro_dcache_lock1_addr::PRO_DCACHE_LOCK1_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_lock1_addr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_lock1_size::R), [`W`](pro_dcache_lock1_size::W)."]
pub type PRO_DCACHE_LOCK1_SIZE = crate::Reg<pro_dcache_lock1_size::PRO_DCACHE_LOCK1_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_lock1_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_mem_sync0::R), [`W`](pro_dcache_mem_sync0::W)."]
pub type PRO_DCACHE_MEM_SYNC0 = crate::Reg<pro_dcache_mem_sync0::PRO_DCACHE_MEM_SYNC0_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_mem_sync0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_mem_sync1::R), [`W`](pro_dcache_mem_sync1::W)."]
pub type PRO_DCACHE_MEM_SYNC1 = crate::Reg<pro_dcache_mem_sync1::PRO_DCACHE_MEM_SYNC1_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_mem_sync1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_preload_addr::R), [`W`](pro_dcache_preload_addr::W)."]
pub type PRO_DCACHE_PRELOAD_ADDR =
    crate::Reg<pro_dcache_preload_addr::PRO_DCACHE_PRELOAD_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_preload_addr;
#[doc = "register description\n\nRead-write, reset value `0x0200`. Fields: [`R`](pro_dcache_preload_size::R), [`W`](pro_dcache_preload_size::W)."]
pub type PRO_DCACHE_PRELOAD_SIZE =
    crate::Reg<pro_dcache_preload_size::PRO_DCACHE_PRELOAD_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_preload_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_autoload_cfg::R), [`W`](pro_dcache_autoload_cfg::W)."]
pub type PRO_DCACHE_AUTOLOAD_CFG =
    crate::Reg<pro_dcache_autoload_cfg::PRO_DCACHE_AUTOLOAD_CFG_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_autoload_cfg;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_autoload_section0_addr::R), [`W`](pro_dcache_autoload_section0_addr::W)."]
pub type PRO_DCACHE_AUTOLOAD_SECTION0_ADDR =
    crate::Reg<pro_dcache_autoload_section0_addr::PRO_DCACHE_AUTOLOAD_SECTION0_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_autoload_section0_addr;
#[doc = "register description\n\nRead-write, reset value `0x8000`. Fields: [`R`](pro_dcache_autoload_section0_size::R), [`W`](pro_dcache_autoload_section0_size::W)."]
pub type PRO_DCACHE_AUTOLOAD_SECTION0_SIZE =
    crate::Reg<pro_dcache_autoload_section0_size::PRO_DCACHE_AUTOLOAD_SECTION0_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_autoload_section0_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_dcache_autoload_section1_addr::R), [`W`](pro_dcache_autoload_section1_addr::W)."]
pub type PRO_DCACHE_AUTOLOAD_SECTION1_ADDR =
    crate::Reg<pro_dcache_autoload_section1_addr::PRO_DCACHE_AUTOLOAD_SECTION1_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_autoload_section1_addr;
#[doc = "register description\n\nRead-write, reset value `0x8000`. Fields: [`R`](pro_dcache_autoload_section1_size::R), [`W`](pro_dcache_autoload_section1_size::W)."]
pub type PRO_DCACHE_AUTOLOAD_SECTION1_SIZE =
    crate::Reg<pro_dcache_autoload_section1_size::PRO_DCACHE_AUTOLOAD_SECTION1_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_autoload_section1_size;
#[doc = "register description\n\nRead-write, reset value `0x0100`. Fields: [`R`](pro_icache_ctrl::R), [`W`](pro_icache_ctrl::W)."]
pub type PRO_ICACHE_CTRL = crate::Reg<pro_icache_ctrl::PRO_ICACHE_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_icache_ctrl;
#[doc = "register description\n\nRead-write, reset value `0x07`. Fields: [`R`](pro_icache_ctrl1::R), [`W`](pro_icache_ctrl1::W)."]
pub type PRO_ICACHE_CTRL1 = crate::Reg<pro_icache_ctrl1::PRO_ICACHE_CTRL1_SPEC>;
#[doc = "register description"]
pub mod pro_icache_ctrl1;
#[doc = "register description\n\nRead-write, reset value `0x05`. Fields: [`R`](pro_icache_tag_power_ctrl::R), [`W`](pro_icache_tag_power_ctrl::W)."]
pub type PRO_ICACHE_TAG_POWER_CTRL =
    crate::Reg<pro_icache_tag_power_ctrl::PRO_ICACHE_TAG_POWER_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_icache_tag_power_ctrl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_lock0_addr::R), [`W`](pro_icache_lock0_addr::W)."]
pub type PRO_ICACHE_LOCK0_ADDR = crate::Reg<pro_icache_lock0_addr::PRO_ICACHE_LOCK0_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_lock0_addr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_lock0_size::R), [`W`](pro_icache_lock0_size::W)."]
pub type PRO_ICACHE_LOCK0_SIZE = crate::Reg<pro_icache_lock0_size::PRO_ICACHE_LOCK0_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_icache_lock0_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_lock1_addr::R), [`W`](pro_icache_lock1_addr::W)."]
pub type PRO_ICACHE_LOCK1_ADDR = crate::Reg<pro_icache_lock1_addr::PRO_ICACHE_LOCK1_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_lock1_addr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_lock1_size::R), [`W`](pro_icache_lock1_size::W)."]
pub type PRO_ICACHE_LOCK1_SIZE = crate::Reg<pro_icache_lock1_size::PRO_ICACHE_LOCK1_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_icache_lock1_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_mem_sync0::R), [`W`](pro_icache_mem_sync0::W)."]
pub type PRO_ICACHE_MEM_SYNC0 = crate::Reg<pro_icache_mem_sync0::PRO_ICACHE_MEM_SYNC0_SPEC>;
#[doc = "register description"]
pub mod pro_icache_mem_sync0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_mem_sync1::R), [`W`](pro_icache_mem_sync1::W)."]
pub type PRO_ICACHE_MEM_SYNC1 = crate::Reg<pro_icache_mem_sync1::PRO_ICACHE_MEM_SYNC1_SPEC>;
#[doc = "register description"]
pub mod pro_icache_mem_sync1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_preload_addr::R), [`W`](pro_icache_preload_addr::W)."]
pub type PRO_ICACHE_PRELOAD_ADDR =
    crate::Reg<pro_icache_preload_addr::PRO_ICACHE_PRELOAD_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_preload_addr;
#[doc = "register description\n\nRead-write, reset value `0x0200`. Fields: [`R`](pro_icache_preload_size::R), [`W`](pro_icache_preload_size::W)."]
pub type PRO_ICACHE_PRELOAD_SIZE =
    crate::Reg<pro_icache_preload_size::PRO_ICACHE_PRELOAD_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_icache_preload_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_autoload_cfg::R), [`W`](pro_icache_autoload_cfg::W)."]
pub type PRO_ICACHE_AUTOLOAD_CFG =
    crate::Reg<pro_icache_autoload_cfg::PRO_ICACHE_AUTOLOAD_CFG_SPEC>;
#[doc = "register description"]
pub mod pro_icache_autoload_cfg;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_autoload_section0_addr::R), [`W`](pro_icache_autoload_section0_addr::W)."]
pub type PRO_ICACHE_AUTOLOAD_SECTION0_ADDR =
    crate::Reg<pro_icache_autoload_section0_addr::PRO_ICACHE_AUTOLOAD_SECTION0_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_autoload_section0_addr;
#[doc = "register description\n\nRead-write, reset value `0x8000`. Fields: [`R`](pro_icache_autoload_section0_size::R), [`W`](pro_icache_autoload_section0_size::W)."]
pub type PRO_ICACHE_AUTOLOAD_SECTION0_SIZE =
    crate::Reg<pro_icache_autoload_section0_size::PRO_ICACHE_AUTOLOAD_SECTION0_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_icache_autoload_section0_size;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_icache_autoload_section1_addr::R), [`W`](pro_icache_autoload_section1_addr::W)."]
pub type PRO_ICACHE_AUTOLOAD_SECTION1_ADDR =
    crate::Reg<pro_icache_autoload_section1_addr::PRO_ICACHE_AUTOLOAD_SECTION1_ADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_autoload_section1_addr;
#[doc = "register description\n\nRead-write, reset value `0x8000`. Fields: [`R`](pro_icache_autoload_section1_size::R), [`W`](pro_icache_autoload_section1_size::W)."]
pub type PRO_ICACHE_AUTOLOAD_SECTION1_SIZE =
    crate::Reg<pro_icache_autoload_section1_size::PRO_ICACHE_AUTOLOAD_SECTION1_SIZE_SPEC>;
#[doc = "register description"]
pub mod pro_icache_autoload_section1_size;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ic_preload_cnt::R)."]
pub type IC_PRELOAD_CNT = crate::Reg<ic_preload_cnt::IC_PRELOAD_CNT_SPEC>;
#[doc = "register description"]
pub mod ic_preload_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ic_preload_miss_cnt::R)."]
pub type IC_PRELOAD_MISS_CNT = crate::Reg<ic_preload_miss_cnt::IC_PRELOAD_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod ic_preload_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_abandon_cnt::R)."]
pub type IBUS2_ABANDON_CNT = crate::Reg<ibus2_abandon_cnt::IBUS2_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus2_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus1_abandon_cnt::R)."]
pub type IBUS1_ABANDON_CNT = crate::Reg<ibus1_abandon_cnt::IBUS1_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus1_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus0_abandon_cnt::R)."]
pub type IBUS0_ABANDON_CNT = crate::Reg<ibus0_abandon_cnt::IBUS0_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus0_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_miss_cnt::R)."]
pub type IBUS2_ACS_MISS_CNT = crate::Reg<ibus2_acs_miss_cnt::IBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus2_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus1_acs_miss_cnt::R)."]
pub type IBUS1_ACS_MISS_CNT = crate::Reg<ibus1_acs_miss_cnt::IBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus1_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus0_acs_miss_cnt::R)."]
pub type IBUS0_ACS_MISS_CNT = crate::Reg<ibus0_acs_miss_cnt::IBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus0_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus2_acs_cnt::R)."]
pub type IBUS2_ACS_CNT = crate::Reg<ibus2_acs_cnt::IBUS2_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus2_acs_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus1_acs_cnt::R)."]
pub type IBUS1_ACS_CNT = crate::Reg<ibus1_acs_cnt::IBUS1_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus1_acs_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](ibus0_acs_cnt::R)."]
pub type IBUS0_ACS_CNT = crate::Reg<ibus0_acs_cnt::IBUS0_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod ibus0_acs_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dc_preload_cnt::R)."]
pub type DC_PRELOAD_CNT = crate::Reg<dc_preload_cnt::DC_PRELOAD_CNT_SPEC>;
#[doc = "register description"]
pub mod dc_preload_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dc_preload_evict_cnt::R)."]
pub type DC_PRELOAD_EVICT_CNT = crate::Reg<dc_preload_evict_cnt::DC_PRELOAD_EVICT_CNT_SPEC>;
#[doc = "register description"]
pub mod dc_preload_evict_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dc_preload_miss_cnt::R)."]
pub type DC_PRELOAD_MISS_CNT = crate::Reg<dc_preload_miss_cnt::DC_PRELOAD_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod dc_preload_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus2_abandon_cnt::R)."]
pub type DBUS2_ABANDON_CNT = crate::Reg<dbus2_abandon_cnt::DBUS2_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus2_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_abandon_cnt::R)."]
pub type DBUS1_ABANDON_CNT = crate::Reg<dbus1_abandon_cnt::DBUS1_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus1_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_abandon_cnt::R)."]
pub type DBUS0_ABANDON_CNT = crate::Reg<dbus0_abandon_cnt::DBUS0_ABANDON_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus0_abandon_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus2_acs_wb_cnt::R)."]
pub type DBUS2_ACS_WB_CNT = crate::Reg<dbus2_acs_wb_cnt::DBUS2_ACS_WB_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus2_acs_wb_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_acs_wb_cnt::R)."]
pub type DBUS1_ACS_WB_CNT = crate::Reg<dbus1_acs_wb_cnt::DBUS1_ACS_WB_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus1_acs_wb_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_acs_wb_cnt::R)."]
pub type DBUS0_ACS_WB_CNT = crate::Reg<dbus0_acs_wb_cnt::DBUS0_ACS_WB_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus0_acs_wb_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus2_acs_miss_cnt::R)."]
pub type DBUS2_ACS_MISS_CNT = crate::Reg<dbus2_acs_miss_cnt::DBUS2_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus2_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_acs_miss_cnt::R)."]
pub type DBUS1_ACS_MISS_CNT = crate::Reg<dbus1_acs_miss_cnt::DBUS1_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus1_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_acs_miss_cnt::R)."]
pub type DBUS0_ACS_MISS_CNT = crate::Reg<dbus0_acs_miss_cnt::DBUS0_ACS_MISS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus0_acs_miss_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus2_acs_cnt::R)."]
pub type DBUS2_ACS_CNT = crate::Reg<dbus2_acs_cnt::DBUS2_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus2_acs_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus1_acs_cnt::R)."]
pub type DBUS1_ACS_CNT = crate::Reg<dbus1_acs_cnt::DBUS1_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus1_acs_cnt;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](dbus0_acs_cnt::R)."]
pub type DBUS0_ACS_CNT = crate::Reg<dbus0_acs_cnt::DBUS0_ACS_CNT_SPEC>;
#[doc = "register description"]
pub mod dbus0_acs_cnt;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](cache_dbg_int_ena::R), [`W`](cache_dbg_int_ena::W)."]
pub type CACHE_DBG_INT_ENA = crate::Reg<cache_dbg_int_ena::CACHE_DBG_INT_ENA_SPEC>;
#[doc = "register description"]
pub mod cache_dbg_int_ena;
#[doc = "register description\n\nWrite-only, reset value `0`. Fields: [`W`](cache_dbg_int_clr::W)."]
pub type CACHE_DBG_INT_CLR = crate::Reg<cache_dbg_int_clr::CACHE_DBG_INT_CLR_SPEC>;
#[doc = "register description"]
pub mod cache_dbg_int_clr;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](cache_dbg_status0::R)."]
pub type CACHE_DBG_STATUS0 = crate::Reg<cache_dbg_status0::CACHE_DBG_STATUS0_SPEC>;
#[doc = "register description"]
pub mod cache_dbg_status0;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](cache_dbg_status1::R)."]
pub type CACHE_DBG_STATUS1 = crate::Reg<cache_dbg_status1::CACHE_DBG_STATUS1_SPEC>;
#[doc = "register description"]
pub mod cache_dbg_status1;
#[doc = "register description\n\nWrite-only, reset value `0`. Fields: [`W`](pro_cache_acs_cnt_clr::W)."]
pub type PRO_CACHE_ACS_CNT_CLR = crate::Reg<pro_cache_acs_cnt_clr::PRO_CACHE_ACS_CNT_CLR_SPEC>;
#[doc = "register description"]
pub mod pro_cache_acs_cnt_clr;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_dcache_reject_st::R)."]
pub type PRO_DCACHE_REJECT_ST = crate::Reg<pro_dcache_reject_st::PRO_DCACHE_REJECT_ST_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_reject_st;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_dcache_reject_vaddr::R)."]
pub type PRO_DCACHE_REJECT_VADDR =
    crate::Reg<pro_dcache_reject_vaddr::PRO_DCACHE_REJECT_VADDR_SPEC>;
#[doc = "register description"]
pub mod pro_dcache_reject_vaddr;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_icache_reject_st::R)."]
pub type PRO_ICACHE_REJECT_ST = crate::Reg<pro_icache_reject_st::PRO_ICACHE_REJECT_ST_SPEC>;
#[doc = "register description"]
pub mod pro_icache_reject_st;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_icache_reject_vaddr::R)."]
pub type PRO_ICACHE_REJECT_VADDR =
    crate::Reg<pro_icache_reject_vaddr::PRO_ICACHE_REJECT_VADDR_SPEC>;
#[doc = "register description"]
pub mod pro_icache_reject_vaddr;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_cache_mmu_fault_content::R)."]
pub type PRO_CACHE_MMU_FAULT_CONTENT =
    crate::Reg<pro_cache_mmu_fault_content::PRO_CACHE_MMU_FAULT_CONTENT_SPEC>;
#[doc = "register description"]
pub mod pro_cache_mmu_fault_content;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_cache_mmu_fault_vaddr::R)."]
pub type PRO_CACHE_MMU_FAULT_VADDR =
    crate::Reg<pro_cache_mmu_fault_vaddr::PRO_CACHE_MMU_FAULT_VADDR_SPEC>;
#[doc = "register description"]
pub mod pro_cache_mmu_fault_vaddr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pro_cache_wrap_around_ctrl::R), [`W`](pro_cache_wrap_around_ctrl::W)."]
pub type PRO_CACHE_WRAP_AROUND_CTRL =
    crate::Reg<pro_cache_wrap_around_ctrl::PRO_CACHE_WRAP_AROUND_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_cache_wrap_around_ctrl;
#[doc = "register description\n\nRead-write, reset value `0x05`. Fields: [`R`](pro_cache_mmu_power_ctrl::R), [`W`](pro_cache_mmu_power_ctrl::W)."]
pub type PRO_CACHE_MMU_POWER_CTRL =
    crate::Reg<pro_cache_mmu_power_ctrl::PRO_CACHE_MMU_POWER_CTRL_SPEC>;
#[doc = "register description"]
pub mod pro_cache_mmu_power_ctrl;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](pro_cache_state::R)."]
pub type PRO_CACHE_STATE = crate::Reg<pro_cache_state::PRO_CACHE_STATE_SPEC>;
#[doc = "register description"]
pub mod pro_cache_state;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_encrypt_decrypt_record_disable::R), [`W`](cache_encrypt_decrypt_record_disable::W)."]
pub type CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE =
    crate::Reg<cache_encrypt_decrypt_record_disable::CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC>;
#[doc = "register description"]
pub mod cache_encrypt_decrypt_record_disable;
#[doc = "register description\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_encrypt_decrypt_clk_force_on::R), [`W`](cache_encrypt_decrypt_clk_force_on::W)."]
pub type CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON =
    crate::Reg<cache_encrypt_decrypt_clk_force_on::CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON_SPEC>;
#[doc = "register description"]
pub mod cache_encrypt_decrypt_clk_force_on;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_bridge_arbiter_ctrl::R), [`W`](cache_bridge_arbiter_ctrl::W)."]
pub type CACHE_BRIDGE_ARBITER_CTRL =
    crate::Reg<cache_bridge_arbiter_ctrl::CACHE_BRIDGE_ARBITER_CTRL_SPEC>;
#[doc = "register description"]
pub mod cache_bridge_arbiter_ctrl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_preload_int_ctrl::R), [`W`](cache_preload_int_ctrl::W)."]
pub type CACHE_PRELOAD_INT_CTRL = crate::Reg<cache_preload_int_ctrl::CACHE_PRELOAD_INT_CTRL_SPEC>;
#[doc = "register description"]
pub mod cache_preload_int_ctrl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cache_sync_int_ctrl::R), [`W`](cache_sync_int_ctrl::W)."]
pub type CACHE_SYNC_INT_CTRL = crate::Reg<cache_sync_int_ctrl::CACHE_SYNC_INT_CTRL_SPEC>;
#[doc = "register description"]
pub mod cache_sync_int_ctrl;
#[doc = "register description\n\nRead-write, reset value `0x03`. Fields: [`R`](cache_conf_misc::R), [`W`](cache_conf_misc::W)."]
pub type CACHE_CONF_MISC = crate::Reg<cache_conf_misc::CACHE_CONF_MISC_SPEC>;
#[doc = "register description"]
pub mod cache_conf_misc;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
pub use crate::aes::{date as pro_extmem_reg_date, DATE as PRO_EXTMEM_REG_DATE};
