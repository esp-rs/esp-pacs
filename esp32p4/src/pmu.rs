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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn hp_active_dig_power(self) -> HP_ACTIVE_DIG_POWER {
        unsafe { <HP_ACTIVE_DIG_POWER>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn hp_active_icg_hp_func(self) -> HP_ACTIVE_ICG_HP_FUNC {
        unsafe { <HP_ACTIVE_ICG_HP_FUNC>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn hp_active_icg_hp_apb(self) -> HP_ACTIVE_ICG_HP_APB {
        unsafe { <HP_ACTIVE_ICG_HP_APB>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn hp_active_icg_modem(self) -> HP_ACTIVE_ICG_MODEM {
        unsafe { <HP_ACTIVE_ICG_MODEM>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn hp_active_hp_sys_cntl(self) -> HP_ACTIVE_HP_SYS_CNTL {
        unsafe { <HP_ACTIVE_HP_SYS_CNTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn hp_active_hp_ck_power(self) -> HP_ACTIVE_HP_CK_POWER {
        unsafe { <HP_ACTIVE_HP_CK_POWER>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn hp_active_bias(self) -> HP_ACTIVE_BIAS {
        unsafe { <HP_ACTIVE_BIAS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn hp_active_backup(self) -> HP_ACTIVE_BACKUP {
        unsafe { <HP_ACTIVE_BACKUP>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn hp_active_backup_clk(self) -> HP_ACTIVE_BACKUP_CLK {
        unsafe { <HP_ACTIVE_BACKUP_CLK>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn hp_active_sysclk(self) -> HP_ACTIVE_SYSCLK {
        unsafe { <HP_ACTIVE_SYSCLK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn hp_active_hp_regulator0(self) -> HP_ACTIVE_HP_REGULATOR0 {
        unsafe { <HP_ACTIVE_HP_REGULATOR0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn hp_active_hp_regulator1(self) -> HP_ACTIVE_HP_REGULATOR1 {
        unsafe { <HP_ACTIVE_HP_REGULATOR1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn hp_active_xtal(self) -> HP_ACTIVE_XTAL {
        unsafe { <HP_ACTIVE_XTAL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_dig_power(self) -> HP_MODEM_DIG_POWER {
        unsafe { <HP_MODEM_DIG_POWER>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_icg_hp_func(self) -> HP_MODEM_ICG_HP_FUNC {
        unsafe { <HP_MODEM_ICG_HP_FUNC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn hp_modem_icg_hp_apb(self) -> HP_MODEM_ICG_HP_APB {
        unsafe { <HP_MODEM_ICG_HP_APB>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_icg_modem(self) -> HP_MODEM_ICG_MODEM {
        unsafe { <HP_MODEM_ICG_MODEM>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_hp_sys_cntl(self) -> HP_MODEM_HP_SYS_CNTL {
        unsafe { <HP_MODEM_HP_SYS_CNTL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_hp_ck_power(self) -> HP_MODEM_HP_CK_POWER {
        unsafe { <HP_MODEM_HP_CK_POWER>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn hp_modem_bias(self) -> HP_MODEM_BIAS {
        unsafe { <HP_MODEM_BIAS>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_backup(self) -> HP_MODEM_BACKUP {
        unsafe { <HP_MODEM_BACKUP>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_backup_clk(self) -> HP_MODEM_BACKUP_CLK {
        unsafe { <HP_MODEM_BACKUP_CLK>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_sysclk(self) -> HP_MODEM_SYSCLK {
        unsafe { <HP_MODEM_SYSCLK>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn hp_modem_hp_regulator0(self) -> HP_MODEM_HP_REGULATOR0 {
        unsafe { <HP_MODEM_HP_REGULATOR0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_hp_regulator1(self) -> HP_MODEM_HP_REGULATOR1 {
        unsafe { <HP_MODEM_HP_REGULATOR1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn hp_modem_xtal(self) -> HP_MODEM_XTAL {
        unsafe { <HP_MODEM_XTAL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_dig_power(self) -> HP_SLEEP_DIG_POWER {
        unsafe { <HP_SLEEP_DIG_POWER>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_icg_hp_func(self) -> HP_SLEEP_ICG_HP_FUNC {
        unsafe { <HP_SLEEP_ICG_HP_FUNC>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_icg_hp_apb(self) -> HP_SLEEP_ICG_HP_APB {
        unsafe { <HP_SLEEP_ICG_HP_APB>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_icg_modem(self) -> HP_SLEEP_ICG_MODEM {
        unsafe { <HP_SLEEP_ICG_MODEM>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_hp_sys_cntl(self) -> HP_SLEEP_HP_SYS_CNTL {
        unsafe { <HP_SLEEP_HP_SYS_CNTL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_hp_ck_power(self) -> HP_SLEEP_HP_CK_POWER {
        unsafe { <HP_SLEEP_HP_CK_POWER>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_bias(self) -> HP_SLEEP_BIAS {
        unsafe { <HP_SLEEP_BIAS>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_backup(self) -> HP_SLEEP_BACKUP {
        unsafe { <HP_SLEEP_BACKUP>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_backup_clk(self) -> HP_SLEEP_BACKUP_CLK {
        unsafe { <HP_SLEEP_BACKUP_CLK>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_sysclk(self) -> HP_SLEEP_SYSCLK {
        unsafe { <HP_SLEEP_SYSCLK>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_hp_regulator0(self) -> HP_SLEEP_HP_REGULATOR0 {
        unsafe { <HP_SLEEP_HP_REGULATOR0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_hp_regulator1(self) -> HP_SLEEP_HP_REGULATOR1 {
        unsafe { <HP_SLEEP_HP_REGULATOR1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_xtal(self) -> HP_SLEEP_XTAL {
        unsafe { <HP_SLEEP_XTAL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_lp_regulator0(self) -> HP_SLEEP_LP_REGULATOR0 {
        unsafe { <HP_SLEEP_LP_REGULATOR0>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_lp_regulator1(self) -> HP_SLEEP_LP_REGULATOR1 {
        unsafe { <HP_SLEEP_LP_REGULATOR1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_lp_dcdc_reserve(self) -> HP_SLEEP_LP_DCDC_RESERVE {
        unsafe { <HP_SLEEP_LP_DCDC_RESERVE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_lp_dig_power(self) -> HP_SLEEP_LP_DIG_POWER {
        unsafe { <HP_SLEEP_LP_DIG_POWER>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - need_des"]
    #[inline(always)]
    pub const fn hp_sleep_lp_ck_power(self) -> HP_SLEEP_LP_CK_POWER {
        unsafe { <HP_SLEEP_LP_CK_POWER>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_lp_bias_reserve(self) -> LP_SLEEP_LP_BIAS_RESERVE {
        unsafe { <LP_SLEEP_LP_BIAS_RESERVE>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_lp_regulator0(self) -> LP_SLEEP_LP_REGULATOR0 {
        unsafe { <LP_SLEEP_LP_REGULATOR0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_lp_regulator1(self) -> LP_SLEEP_LP_REGULATOR1 {
        unsafe { <LP_SLEEP_LP_REGULATOR1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_xtal(self) -> LP_SLEEP_XTAL {
        unsafe { <LP_SLEEP_XTAL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_lp_dig_power(self) -> LP_SLEEP_LP_DIG_POWER {
        unsafe { <LP_SLEEP_LP_DIG_POWER>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_lp_ck_power(self) -> LP_SLEEP_LP_CK_POWER {
        unsafe { <LP_SLEEP_LP_CK_POWER>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - need_des"]
    #[inline(always)]
    pub const fn lp_sleep_bias(self) -> LP_SLEEP_BIAS {
        unsafe { <LP_SLEEP_BIAS>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - need_des"]
    #[inline(always)]
    pub const fn imm_hp_ck_power(self) -> IMM_HP_CK_POWER {
        unsafe { <IMM_HP_CK_POWER>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - need_des"]
    #[inline(always)]
    pub const fn imm_sleep_sysclk(self) -> IMM_SLEEP_SYSCLK {
        unsafe { <IMM_SLEEP_SYSCLK>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - need_des"]
    #[inline(always)]
    pub const fn imm_hp_func_icg(self) -> IMM_HP_FUNC_ICG {
        unsafe { <IMM_HP_FUNC_ICG>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - need_des"]
    #[inline(always)]
    pub const fn imm_hp_apb_icg(self) -> IMM_HP_APB_ICG {
        unsafe { <IMM_HP_APB_ICG>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - need_des"]
    #[inline(always)]
    pub const fn imm_modem_icg(self) -> IMM_MODEM_ICG {
        unsafe { <IMM_MODEM_ICG>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - need_des"]
    #[inline(always)]
    pub const fn imm_lp_icg(self) -> IMM_LP_ICG {
        unsafe { <IMM_LP_ICG>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - need_des"]
    #[inline(always)]
    pub const fn imm_pad_hold_all(self) -> IMM_PAD_HOLD_ALL {
        unsafe { <IMM_PAD_HOLD_ALL>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - need_des"]
    #[inline(always)]
    pub const fn imm_i2c_iso(self) -> IMM_I2C_ISO {
        unsafe { <IMM_I2C_ISO>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - need_des"]
    #[inline(always)]
    pub const fn power_wait_timer0(self) -> POWER_WAIT_TIMER0 {
        unsafe { <POWER_WAIT_TIMER0>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - need_des"]
    #[inline(always)]
    pub const fn power_wait_timer1(self) -> POWER_WAIT_TIMER1 {
        unsafe { <POWER_WAIT_TIMER1>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - need_des"]
    #[inline(always)]
    pub const fn power_pd_top_cntl(self) -> POWER_PD_TOP_CNTL {
        unsafe { <POWER_PD_TOP_CNTL>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - need_des"]
    #[inline(always)]
    pub const fn power_pd_cnnt_cntl(self) -> POWER_PD_CNNT_CNTL {
        unsafe { <POWER_PD_CNNT_CNTL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - need_des"]
    #[inline(always)]
    pub const fn power_pd_hpmem_cntl(self) -> POWER_PD_HPMEM_CNTL {
        unsafe { <POWER_PD_HPMEM_CNTL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn power_pd_top_mask(self) -> POWER_PD_TOP_MASK {
        unsafe { <POWER_PD_TOP_MASK>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - need_des"]
    #[inline(always)]
    pub const fn power_pd_cnnt_mask(self) -> POWER_PD_CNNT_MASK {
        unsafe { <POWER_PD_CNNT_MASK>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - need_des"]
    #[inline(always)]
    pub const fn power_pd_hpmem_mask(self) -> POWER_PD_HPMEM_MASK {
        unsafe { <POWER_PD_HPMEM_MASK>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - need_des"]
    #[inline(always)]
    pub const fn power_dcdc_switch(self) -> POWER_DCDC_SWITCH {
        unsafe { <POWER_DCDC_SWITCH>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - need_des"]
    #[inline(always)]
    pub const fn power_pd_lpperi_cntl(self) -> POWER_PD_LPPERI_CNTL {
        unsafe { <POWER_PD_LPPERI_CNTL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - need_des"]
    #[inline(always)]
    pub const fn power_pd_lpperi_mask(self) -> POWER_PD_LPPERI_MASK {
        unsafe { <POWER_PD_LPPERI_MASK>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - need_des"]
    #[inline(always)]
    pub const fn power_hp_pad(self) -> POWER_HP_PAD {
        unsafe { <POWER_HP_PAD>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - need_des"]
    #[inline(always)]
    pub const fn power_ck_wait_cntl(self) -> POWER_CK_WAIT_CNTL {
        unsafe { <POWER_CK_WAIT_CNTL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl0(self) -> SLP_WAKEUP_CNTL0 {
        unsafe { <SLP_WAKEUP_CNTL0>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl1(self) -> SLP_WAKEUP_CNTL1 {
        unsafe { <SLP_WAKEUP_CNTL1>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl2(self) -> SLP_WAKEUP_CNTL2 {
        unsafe { <SLP_WAKEUP_CNTL2>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl3(self) -> SLP_WAKEUP_CNTL3 {
        unsafe { <SLP_WAKEUP_CNTL3>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl4(self) -> SLP_WAKEUP_CNTL4 {
        unsafe { <SLP_WAKEUP_CNTL4>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl5(self) -> SLP_WAKEUP_CNTL5 {
        unsafe { <SLP_WAKEUP_CNTL5>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl6(self) -> SLP_WAKEUP_CNTL6 {
        unsafe { <SLP_WAKEUP_CNTL6>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl7(self) -> SLP_WAKEUP_CNTL7 {
        unsafe { <SLP_WAKEUP_CNTL7>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_cntl8(self) -> SLP_WAKEUP_CNTL8 {
        unsafe { <SLP_WAKEUP_CNTL8>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_status0(self) -> SLP_WAKEUP_STATUS0 {
        unsafe { <SLP_WAKEUP_STATUS0>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_status1(self) -> SLP_WAKEUP_STATUS1 {
        unsafe { <SLP_WAKEUP_STATUS1>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - need_des"]
    #[inline(always)]
    pub const fn slp_wakeup_status2(self) -> SLP_WAKEUP_STATUS2 {
        unsafe { <SLP_WAKEUP_STATUS2>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - need_des"]
    #[inline(always)]
    pub const fn hp_ck_poweron(self) -> HP_CK_POWERON {
        unsafe { <HP_CK_POWERON>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - need_des"]
    #[inline(always)]
    pub const fn hp_ck_cntl(self) -> HP_CK_CNTL {
        unsafe { <HP_CK_CNTL>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - need_des"]
    #[inline(always)]
    pub const fn por_status(self) -> POR_STATUS {
        unsafe { <POR_STATUS>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - need_des"]
    #[inline(always)]
    pub const fn rf_pwc(self) -> RF_PWC {
        unsafe { <RF_PWC>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - need_des"]
    #[inline(always)]
    pub const fn backup_cfg(self) -> BACKUP_CFG {
        unsafe { <BACKUP_CFG>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - need_des"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - need_des"]
    #[inline(always)]
    pub const fn lp_int_raw(self) -> LP_INT_RAW {
        unsafe { <LP_INT_RAW>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - need_des"]
    #[inline(always)]
    pub const fn lp_int_st(self) -> LP_INT_ST {
        unsafe { <LP_INT_ST>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - need_des"]
    #[inline(always)]
    pub const fn lp_int_ena(self) -> LP_INT_ENA {
        unsafe { <LP_INT_ENA>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - need_des"]
    #[inline(always)]
    pub const fn lp_int_clr(self) -> LP_INT_CLR {
        unsafe { <LP_INT_CLR>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr0(self) -> LP_CPU_PWR0 {
        unsafe { <LP_CPU_PWR0>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr1(self) -> LP_CPU_PWR1 {
        unsafe { <LP_CPU_PWR1>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr2(self) -> LP_CPU_PWR2 {
        unsafe { <LP_CPU_PWR2>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr3(self) -> LP_CPU_PWR3 {
        unsafe { <LP_CPU_PWR3>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr4(self) -> LP_CPU_PWR4 {
        unsafe { <LP_CPU_PWR4>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_pwr5(self) -> LP_CPU_PWR5 {
        unsafe { <LP_CPU_PWR5>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - need_des"]
    #[inline(always)]
    pub const fn hp_lp_cpu_comm(self) -> HP_LP_CPU_COMM {
        unsafe { <HP_LP_CPU_COMM>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - need_des"]
    #[inline(always)]
    pub const fn hp_regulator_cfg(self) -> HP_REGULATOR_CFG {
        unsafe { <HP_REGULATOR_CFG>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - need_des"]
    #[inline(always)]
    pub const fn main_state(self) -> MAIN_STATE {
        unsafe { <MAIN_STATE>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - need_des"]
    #[inline(always)]
    pub const fn pwr_state(self) -> PWR_STATE {
        unsafe { <PWR_STATE>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - need_des"]
    #[inline(always)]
    pub const fn clk_state0(self) -> CLK_STATE0 {
        unsafe { <CLK_STATE0>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - need_des"]
    #[inline(always)]
    pub const fn clk_state1(self) -> CLK_STATE1 {
        unsafe { <CLK_STATE1>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - need_des"]
    #[inline(always)]
    pub const fn clk_state2(self) -> CLK_STATE2 {
        unsafe { <CLK_STATE2>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p1a(self) -> EXT_LDO_P0_0P1A {
        unsafe { <EXT_LDO_P0_0P1A>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p1a_ana(self) -> EXT_LDO_P0_0P1A_ANA {
        unsafe { <EXT_LDO_P0_0P1A_ANA>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p2a(self) -> EXT_LDO_P0_0P2A {
        unsafe { <EXT_LDO_P0_0P2A>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p2a_ana(self) -> EXT_LDO_P0_0P2A_ANA {
        unsafe { <EXT_LDO_P0_0P2A_ANA>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p3a(self) -> EXT_LDO_P0_0P3A {
        unsafe { <EXT_LDO_P0_0P3A>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p0_0p3a_ana(self) -> EXT_LDO_P0_0P3A_ANA {
        unsafe { <EXT_LDO_P0_0P3A_ANA>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p1a(self) -> EXT_LDO_P1_0P1A {
        unsafe { <EXT_LDO_P1_0P1A>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p1a_ana(self) -> EXT_LDO_P1_0P1A_ANA {
        unsafe { <EXT_LDO_P1_0P1A_ANA>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p2a(self) -> EXT_LDO_P1_0P2A {
        unsafe { <EXT_LDO_P1_0P2A>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p2a_ana(self) -> EXT_LDO_P1_0P2A_ANA {
        unsafe { <EXT_LDO_P1_0P2A_ANA>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p3a(self) -> EXT_LDO_P1_0P3A {
        unsafe { <EXT_LDO_P1_0P3A>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - need_des"]
    #[inline(always)]
    pub const fn ext_ldo_p1_0p3a_ana(self) -> EXT_LDO_P1_0P3A_ANA {
        unsafe { <EXT_LDO_P1_0P3A_ANA>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup_lv(self) -> EXT_WAKEUP_LV {
        unsafe { <EXT_WAKEUP_LV>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup_sel(self) -> EXT_WAKEUP_SEL {
        unsafe { <EXT_WAKEUP_SEL>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup_st(self) -> EXT_WAKEUP_ST {
        unsafe { <EXT_WAKEUP_ST>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup_cntl(self) -> EXT_WAKEUP_CNTL {
        unsafe { <EXT_WAKEUP_CNTL>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - need_des"]
    #[inline(always)]
    pub const fn sdio_wakeup_cntl(self) -> SDIO_WAKEUP_CNTL {
        unsafe { <SDIO_WAKEUP_CNTL>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - need_des"]
    #[inline(always)]
    pub const fn xtal_slp(self) -> XTAL_SLP {
        unsafe { <XTAL_SLP>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - need_des"]
    #[inline(always)]
    pub const fn cpu_sw_stall(self) -> CPU_SW_STALL {
        unsafe { <CPU_SW_STALL>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - need_des"]
    #[inline(always)]
    pub const fn dcm_ctrl(self) -> DCM_CTRL {
        unsafe { <DCM_CTRL>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - need_des"]
    #[inline(always)]
    pub const fn dcm_wait_delay(self) -> DCM_WAIT_DELAY {
        unsafe { <DCM_WAIT_DELAY>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - need_des"]
    #[inline(always)]
    pub const fn vddbat_cfg(self) -> VDDBAT_CFG {
        unsafe { <VDDBAT_CFG>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - need_des"]
    #[inline(always)]
    pub const fn touch_pwr_cntl(self) -> TOUCH_PWR_CNTL {
        unsafe { <TOUCH_PWR_CNTL>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - need_des"]
    #[inline(always)]
    pub const fn rdn_eco(self) -> RDN_ECO {
        unsafe { <RDN_ECO>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - need_des"]
    #[inline(always)]
    pub const fn power_pd_hp_cpu_cntl(self) -> POWER_PD_HP_CPU_CNTL {
        unsafe { <POWER_PD_HP_CPU_CNTL>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - need_des"]
    #[inline(always)]
    pub const fn power_pd_hp_cpu_mask(self) -> POWER_PD_HP_CPU_MASK {
        unsafe { <POWER_PD_HP_CPU_MASK>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_dig_power::R), [`W`](hp_active_dig_power::W)."]
pub type HP_ACTIVE_DIG_POWER = crate::Reg<hp_active_dig_power::HP_ACTIVE_DIG_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_active_dig_power;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp_active_icg_hp_func::R), [`W`](hp_active_icg_hp_func::W)."]
pub type HP_ACTIVE_ICG_HP_FUNC = crate::Reg<hp_active_icg_hp_func::HP_ACTIVE_ICG_HP_FUNC_SPEC>;
#[doc = "need_des"]
pub mod hp_active_icg_hp_func;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp_active_icg_hp_apb::R), [`W`](hp_active_icg_hp_apb::W)."]
pub type HP_ACTIVE_ICG_HP_APB = crate::Reg<hp_active_icg_hp_apb::HP_ACTIVE_ICG_HP_APB_SPEC>;
#[doc = "need_des"]
pub mod hp_active_icg_hp_apb;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_icg_modem::R), [`W`](hp_active_icg_modem::W)."]
pub type HP_ACTIVE_ICG_MODEM = crate::Reg<hp_active_icg_modem::HP_ACTIVE_ICG_MODEM_SPEC>;
#[doc = "need_des"]
pub mod hp_active_icg_modem;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_hp_sys_cntl::R), [`W`](hp_active_hp_sys_cntl::W)."]
pub type HP_ACTIVE_HP_SYS_CNTL = crate::Reg<hp_active_hp_sys_cntl::HP_ACTIVE_HP_SYS_CNTL_SPEC>;
#[doc = "need_des"]
pub mod hp_active_hp_sys_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_hp_ck_power::R), [`W`](hp_active_hp_ck_power::W)."]
pub type HP_ACTIVE_HP_CK_POWER = crate::Reg<hp_active_hp_ck_power::HP_ACTIVE_HP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_active_hp_ck_power;
#[doc = "need_des\n\nRead-write, reset value `0x0050_0000`. Fields: [`R`](hp_active_bias::R), [`W`](hp_active_bias::W)."]
pub type HP_ACTIVE_BIAS = crate::Reg<hp_active_bias::HP_ACTIVE_BIAS_SPEC>;
#[doc = "need_des"]
pub mod hp_active_bias;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_backup::R), [`W`](hp_active_backup::W)."]
pub type HP_ACTIVE_BACKUP = crate::Reg<hp_active_backup::HP_ACTIVE_BACKUP_SPEC>;
#[doc = "need_des"]
pub mod hp_active_backup;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_backup_clk::R), [`W`](hp_active_backup_clk::W)."]
pub type HP_ACTIVE_BACKUP_CLK = crate::Reg<hp_active_backup_clk::HP_ACTIVE_BACKUP_CLK_SPEC>;
#[doc = "need_des"]
pub mod hp_active_backup_clk;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_sysclk::R), [`W`](hp_active_sysclk::W)."]
pub type HP_ACTIVE_SYSCLK = crate::Reg<hp_active_sysclk::HP_ACTIVE_SYSCLK_SPEC>;
#[doc = "need_des"]
pub mod hp_active_sysclk;
#[doc = "need_des\n\nRead-write, reset value `0xc667_7180`. Fields: [`R`](hp_active_hp_regulator0::R), [`W`](hp_active_hp_regulator0::W)."]
pub type HP_ACTIVE_HP_REGULATOR0 =
    crate::Reg<hp_active_hp_regulator0::HP_ACTIVE_HP_REGULATOR0_SPEC>;
#[doc = "need_des"]
pub mod hp_active_hp_regulator0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_active_hp_regulator1::R), [`W`](hp_active_hp_regulator1::W)."]
pub type HP_ACTIVE_HP_REGULATOR1 =
    crate::Reg<hp_active_hp_regulator1::HP_ACTIVE_HP_REGULATOR1_SPEC>;
#[doc = "need_des"]
pub mod hp_active_hp_regulator1;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_active_xtal::R), [`W`](hp_active_xtal::W)."]
pub type HP_ACTIVE_XTAL = crate::Reg<hp_active_xtal::HP_ACTIVE_XTAL_SPEC>;
#[doc = "need_des"]
pub mod hp_active_xtal;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_modem_dig_power::R), [`W`](hp_modem_dig_power::W)."]
pub type HP_MODEM_DIG_POWER = crate::Reg<hp_modem_dig_power::HP_MODEM_DIG_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_dig_power;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_icg_hp_func::W)."]
pub type HP_MODEM_ICG_HP_FUNC = crate::Reg<hp_modem_icg_hp_func::HP_MODEM_ICG_HP_FUNC_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_icg_hp_func;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_icg_hp_apb::W)."]
pub type HP_MODEM_ICG_HP_APB = crate::Reg<hp_modem_icg_hp_apb::HP_MODEM_ICG_HP_APB_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_icg_hp_apb;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_icg_modem::W)."]
pub type HP_MODEM_ICG_MODEM = crate::Reg<hp_modem_icg_modem::HP_MODEM_ICG_MODEM_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_icg_modem;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_hp_sys_cntl::W)."]
pub type HP_MODEM_HP_SYS_CNTL = crate::Reg<hp_modem_hp_sys_cntl::HP_MODEM_HP_SYS_CNTL_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_hp_sys_cntl;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_hp_ck_power::W)."]
pub type HP_MODEM_HP_CK_POWER = crate::Reg<hp_modem_hp_ck_power::HP_MODEM_HP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_hp_ck_power;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_bias::W)."]
pub type HP_MODEM_BIAS = crate::Reg<hp_modem_bias::HP_MODEM_BIAS_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_bias;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_backup::W)."]
pub type HP_MODEM_BACKUP = crate::Reg<hp_modem_backup::HP_MODEM_BACKUP_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_backup;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_backup_clk::W)."]
pub type HP_MODEM_BACKUP_CLK = crate::Reg<hp_modem_backup_clk::HP_MODEM_BACKUP_CLK_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_backup_clk;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_sysclk::W)."]
pub type HP_MODEM_SYSCLK = crate::Reg<hp_modem_sysclk::HP_MODEM_SYSCLK_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_sysclk;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_hp_regulator0::W)."]
pub type HP_MODEM_HP_REGULATOR0 = crate::Reg<hp_modem_hp_regulator0::HP_MODEM_HP_REGULATOR0_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_hp_regulator0;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_hp_regulator1::W)."]
pub type HP_MODEM_HP_REGULATOR1 = crate::Reg<hp_modem_hp_regulator1::HP_MODEM_HP_REGULATOR1_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_hp_regulator1;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_modem_xtal::W)."]
pub type HP_MODEM_XTAL = crate::Reg<hp_modem_xtal::HP_MODEM_XTAL_SPEC>;
#[doc = "need_des"]
pub mod hp_modem_xtal;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_dig_power::R), [`W`](hp_sleep_dig_power::W)."]
pub type HP_SLEEP_DIG_POWER = crate::Reg<hp_sleep_dig_power::HP_SLEEP_DIG_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_dig_power;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp_sleep_icg_hp_func::R), [`W`](hp_sleep_icg_hp_func::W)."]
pub type HP_SLEEP_ICG_HP_FUNC = crate::Reg<hp_sleep_icg_hp_func::HP_SLEEP_ICG_HP_FUNC_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_icg_hp_func;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp_sleep_icg_hp_apb::R), [`W`](hp_sleep_icg_hp_apb::W)."]
pub type HP_SLEEP_ICG_HP_APB = crate::Reg<hp_sleep_icg_hp_apb::HP_SLEEP_ICG_HP_APB_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_icg_hp_apb;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_icg_modem::R), [`W`](hp_sleep_icg_modem::W)."]
pub type HP_SLEEP_ICG_MODEM = crate::Reg<hp_sleep_icg_modem::HP_SLEEP_ICG_MODEM_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_icg_modem;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_hp_sys_cntl::R), [`W`](hp_sleep_hp_sys_cntl::W)."]
pub type HP_SLEEP_HP_SYS_CNTL = crate::Reg<hp_sleep_hp_sys_cntl::HP_SLEEP_HP_SYS_CNTL_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_hp_sys_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_hp_ck_power::R), [`W`](hp_sleep_hp_ck_power::W)."]
pub type HP_SLEEP_HP_CK_POWER = crate::Reg<hp_sleep_hp_ck_power::HP_SLEEP_HP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_hp_ck_power;
#[doc = "need_des\n\nRead-write, reset value `0x0050_0000`. Fields: [`R`](hp_sleep_bias::R), [`W`](hp_sleep_bias::W)."]
pub type HP_SLEEP_BIAS = crate::Reg<hp_sleep_bias::HP_SLEEP_BIAS_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_bias;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_backup::R), [`W`](hp_sleep_backup::W)."]
pub type HP_SLEEP_BACKUP = crate::Reg<hp_sleep_backup::HP_SLEEP_BACKUP_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_backup;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_backup_clk::R), [`W`](hp_sleep_backup_clk::W)."]
pub type HP_SLEEP_BACKUP_CLK = crate::Reg<hp_sleep_backup_clk::HP_SLEEP_BACKUP_CLK_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_backup_clk;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_sysclk::R), [`W`](hp_sleep_sysclk::W)."]
pub type HP_SLEEP_SYSCLK = crate::Reg<hp_sleep_sysclk::HP_SLEEP_SYSCLK_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_sysclk;
#[doc = "need_des\n\nRead-write, reset value `0xc667_0000`. Fields: [`R`](hp_sleep_hp_regulator0::R), [`W`](hp_sleep_hp_regulator0::W)."]
pub type HP_SLEEP_HP_REGULATOR0 = crate::Reg<hp_sleep_hp_regulator0::HP_SLEEP_HP_REGULATOR0_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_hp_regulator0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_hp_regulator1::R), [`W`](hp_sleep_hp_regulator1::W)."]
pub type HP_SLEEP_HP_REGULATOR1 = crate::Reg<hp_sleep_hp_regulator1::HP_SLEEP_HP_REGULATOR1_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_hp_regulator1;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_sleep_xtal::R), [`W`](hp_sleep_xtal::W)."]
pub type HP_SLEEP_XTAL = crate::Reg<hp_sleep_xtal::HP_SLEEP_XTAL_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_xtal;
#[doc = "need_des\n\nRead-write, reset value `0xc660_0000`. Fields: [`R`](hp_sleep_lp_regulator0::R), [`W`](hp_sleep_lp_regulator0::W)."]
pub type HP_SLEEP_LP_REGULATOR0 = crate::Reg<hp_sleep_lp_regulator0::HP_SLEEP_LP_REGULATOR0_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_lp_regulator0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_lp_regulator1::R), [`W`](hp_sleep_lp_regulator1::W)."]
pub type HP_SLEEP_LP_REGULATOR1 = crate::Reg<hp_sleep_lp_regulator1::HP_SLEEP_LP_REGULATOR1_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_lp_regulator1;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_sleep_lp_dcdc_reserve::W)."]
pub type HP_SLEEP_LP_DCDC_RESERVE =
    crate::Reg<hp_sleep_lp_dcdc_reserve::HP_SLEEP_LP_DCDC_RESERVE_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_lp_dcdc_reserve;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_sleep_lp_dig_power::R), [`W`](hp_sleep_lp_dig_power::W)."]
pub type HP_SLEEP_LP_DIG_POWER = crate::Reg<hp_sleep_lp_dig_power::HP_SLEEP_LP_DIG_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_lp_dig_power;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](hp_sleep_lp_ck_power::R), [`W`](hp_sleep_lp_ck_power::W)."]
pub type HP_SLEEP_LP_CK_POWER = crate::Reg<hp_sleep_lp_ck_power::HP_SLEEP_LP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod hp_sleep_lp_ck_power;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](lp_sleep_lp_bias_reserve::W)."]
pub type LP_SLEEP_LP_BIAS_RESERVE =
    crate::Reg<lp_sleep_lp_bias_reserve::LP_SLEEP_LP_BIAS_RESERVE_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_lp_bias_reserve;
#[doc = "need_des\n\nRead-write, reset value `0xc660_0000`. Fields: [`R`](lp_sleep_lp_regulator0::R), [`W`](lp_sleep_lp_regulator0::W)."]
pub type LP_SLEEP_LP_REGULATOR0 = crate::Reg<lp_sleep_lp_regulator0::LP_SLEEP_LP_REGULATOR0_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_lp_regulator0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_sleep_lp_regulator1::R), [`W`](lp_sleep_lp_regulator1::W)."]
pub type LP_SLEEP_LP_REGULATOR1 = crate::Reg<lp_sleep_lp_regulator1::LP_SLEEP_LP_REGULATOR1_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_lp_regulator1;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](lp_sleep_xtal::R), [`W`](lp_sleep_xtal::W)."]
pub type LP_SLEEP_XTAL = crate::Reg<lp_sleep_xtal::LP_SLEEP_XTAL_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_xtal;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_sleep_lp_dig_power::R), [`W`](lp_sleep_lp_dig_power::W)."]
pub type LP_SLEEP_LP_DIG_POWER = crate::Reg<lp_sleep_lp_dig_power::LP_SLEEP_LP_DIG_POWER_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_lp_dig_power;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](lp_sleep_lp_ck_power::R), [`W`](lp_sleep_lp_ck_power::W)."]
pub type LP_SLEEP_LP_CK_POWER = crate::Reg<lp_sleep_lp_ck_power::LP_SLEEP_LP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_lp_ck_power;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_sleep_bias::R), [`W`](lp_sleep_bias::W)."]
pub type LP_SLEEP_BIAS = crate::Reg<lp_sleep_bias::LP_SLEEP_BIAS_SPEC>;
#[doc = "need_des"]
pub mod lp_sleep_bias;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](imm_hp_ck_power::R), [`W`](imm_hp_ck_power::W)."]
pub type IMM_HP_CK_POWER = crate::Reg<imm_hp_ck_power::IMM_HP_CK_POWER_SPEC>;
#[doc = "need_des"]
pub mod imm_hp_ck_power;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_sleep_sysclk::W)."]
pub type IMM_SLEEP_SYSCLK = crate::Reg<imm_sleep_sysclk::IMM_SLEEP_SYSCLK_SPEC>;
#[doc = "need_des"]
pub mod imm_sleep_sysclk;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_hp_func_icg::W)."]
pub type IMM_HP_FUNC_ICG = crate::Reg<imm_hp_func_icg::IMM_HP_FUNC_ICG_SPEC>;
#[doc = "need_des"]
pub mod imm_hp_func_icg;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_hp_apb_icg::W)."]
pub type IMM_HP_APB_ICG = crate::Reg<imm_hp_apb_icg::IMM_HP_APB_ICG_SPEC>;
#[doc = "need_des"]
pub mod imm_hp_apb_icg;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_modem_icg::W)."]
pub type IMM_MODEM_ICG = crate::Reg<imm_modem_icg::IMM_MODEM_ICG_SPEC>;
#[doc = "need_des"]
pub mod imm_modem_icg;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_lp_icg::W)."]
pub type IMM_LP_ICG = crate::Reg<imm_lp_icg::IMM_LP_ICG_SPEC>;
#[doc = "need_des"]
pub mod imm_lp_icg;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](imm_pad_hold_all::R), [`W`](imm_pad_hold_all::W)."]
pub type IMM_PAD_HOLD_ALL = crate::Reg<imm_pad_hold_all::IMM_PAD_HOLD_ALL_SPEC>;
#[doc = "need_des"]
pub mod imm_pad_hold_all;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](imm_i2c_iso::W)."]
pub type IMM_I2C_ISO = crate::Reg<imm_i2c_iso::IMM_I2C_ISO_SPEC>;
#[doc = "need_des"]
pub mod imm_i2c_iso;
#[doc = "need_des\n\nRead-write, reset value `0x7fbf_dfe0`. Fields: [`R`](power_wait_timer0::R), [`W`](power_wait_timer0::W)."]
pub type POWER_WAIT_TIMER0 = crate::Reg<power_wait_timer0::POWER_WAIT_TIMER0_SPEC>;
#[doc = "need_des"]
pub mod power_wait_timer0;
#[doc = "need_des\n\nRead-write, reset value `0x7fbf_dfe0`. Fields: [`R`](power_wait_timer1::R), [`W`](power_wait_timer1::W)."]
pub type POWER_WAIT_TIMER1 = crate::Reg<power_wait_timer1::POWER_WAIT_TIMER1_SPEC>;
#[doc = "need_des"]
pub mod power_wait_timer1;
#[doc = "need_des\n\nRead-write, reset value `0x1c`. Fields: [`R`](power_pd_top_cntl::R), [`W`](power_pd_top_cntl::W)."]
pub type POWER_PD_TOP_CNTL = crate::Reg<power_pd_top_cntl::POWER_PD_TOP_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_pd_top_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x1c`. Fields: [`R`](power_pd_cnnt_cntl::R), [`W`](power_pd_cnnt_cntl::W)."]
pub type POWER_PD_CNNT_CNTL = crate::Reg<power_pd_cnnt_cntl::POWER_PD_CNNT_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_pd_cnnt_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x1c`. Fields: [`R`](power_pd_hpmem_cntl::R), [`W`](power_pd_hpmem_cntl::W)."]
pub type POWER_PD_HPMEM_CNTL = crate::Reg<power_pd_hpmem_cntl::POWER_PD_HPMEM_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_pd_hpmem_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_pd_top_mask::R), [`W`](power_pd_top_mask::W)."]
pub type POWER_PD_TOP_MASK = crate::Reg<power_pd_top_mask::POWER_PD_TOP_MASK_SPEC>;
#[doc = "need_des"]
pub mod power_pd_top_mask;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_pd_cnnt_mask::R), [`W`](power_pd_cnnt_mask::W)."]
pub type POWER_PD_CNNT_MASK = crate::Reg<power_pd_cnnt_mask::POWER_PD_CNNT_MASK_SPEC>;
#[doc = "need_des"]
pub mod power_pd_cnnt_mask;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_pd_hpmem_mask::R), [`W`](power_pd_hpmem_mask::W)."]
pub type POWER_PD_HPMEM_MASK = crate::Reg<power_pd_hpmem_mask::POWER_PD_HPMEM_MASK_SPEC>;
#[doc = "need_des"]
pub mod power_pd_hpmem_mask;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](power_dcdc_switch::R), [`W`](power_dcdc_switch::W)."]
pub type POWER_DCDC_SWITCH = crate::Reg<power_dcdc_switch::POWER_DCDC_SWITCH_SPEC>;
#[doc = "need_des"]
pub mod power_dcdc_switch;
#[doc = "need_des\n\nRead-write, reset value `0x1c`. Fields: [`R`](power_pd_lpperi_cntl::R), [`W`](power_pd_lpperi_cntl::W)."]
pub type POWER_PD_LPPERI_CNTL = crate::Reg<power_pd_lpperi_cntl::POWER_PD_LPPERI_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_pd_lpperi_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_pd_lpperi_mask::R), [`W`](power_pd_lpperi_mask::W)."]
pub type POWER_PD_LPPERI_MASK = crate::Reg<power_pd_lpperi_mask::POWER_PD_LPPERI_MASK_SPEC>;
#[doc = "need_des"]
pub mod power_pd_lpperi_mask;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_hp_pad::R), [`W`](power_hp_pad::W)."]
pub type POWER_HP_PAD = crate::Reg<power_hp_pad::POWER_HP_PAD_SPEC>;
#[doc = "need_des"]
pub mod power_hp_pad;
#[doc = "need_des\n\nRead-write, reset value `0x0100_0100`. Fields: [`R`](power_ck_wait_cntl::R), [`W`](power_ck_wait_cntl::W)."]
pub type POWER_CK_WAIT_CNTL = crate::Reg<power_ck_wait_cntl::POWER_CK_WAIT_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_ck_wait_cntl;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](slp_wakeup_cntl0::W)."]
pub type SLP_WAKEUP_CNTL0 = crate::Reg<slp_wakeup_cntl0::SLP_WAKEUP_CNTL0_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](slp_wakeup_cntl1::R), [`W`](slp_wakeup_cntl1::W)."]
pub type SLP_WAKEUP_CNTL1 = crate::Reg<slp_wakeup_cntl1::SLP_WAKEUP_CNTL1_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](slp_wakeup_cntl2::R), [`W`](slp_wakeup_cntl2::W)."]
pub type SLP_WAKEUP_CNTL2 = crate::Reg<slp_wakeup_cntl2::SLP_WAKEUP_CNTL2_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](slp_wakeup_cntl3::R), [`W`](slp_wakeup_cntl3::W)."]
pub type SLP_WAKEUP_CNTL3 = crate::Reg<slp_wakeup_cntl3::SLP_WAKEUP_CNTL3_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl3;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](slp_wakeup_cntl4::W)."]
pub type SLP_WAKEUP_CNTL4 = crate::Reg<slp_wakeup_cntl4::SLP_WAKEUP_CNTL4_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl4;
#[doc = "need_des\n\nRead-write, reset value `0x0100_0080`. Fields: [`R`](slp_wakeup_cntl5::R), [`W`](slp_wakeup_cntl5::W)."]
pub type SLP_WAKEUP_CNTL5 = crate::Reg<slp_wakeup_cntl5::SLP_WAKEUP_CNTL5_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl5;
#[doc = "need_des\n\nRead-write, reset value `0x80`. Fields: [`R`](slp_wakeup_cntl6::R), [`W`](slp_wakeup_cntl6::W)."]
pub type SLP_WAKEUP_CNTL6 = crate::Reg<slp_wakeup_cntl6::SLP_WAKEUP_CNTL6_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl6;
#[doc = "need_des\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](slp_wakeup_cntl7::R), [`W`](slp_wakeup_cntl7::W)."]
pub type SLP_WAKEUP_CNTL7 = crate::Reg<slp_wakeup_cntl7::SLP_WAKEUP_CNTL7_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl7;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](slp_wakeup_cntl8::R), [`W`](slp_wakeup_cntl8::W)."]
pub type SLP_WAKEUP_CNTL8 = crate::Reg<slp_wakeup_cntl8::SLP_WAKEUP_CNTL8_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_cntl8;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](slp_wakeup_status0::R)."]
pub type SLP_WAKEUP_STATUS0 = crate::Reg<slp_wakeup_status0::SLP_WAKEUP_STATUS0_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_status0;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](slp_wakeup_status1::R)."]
pub type SLP_WAKEUP_STATUS1 = crate::Reg<slp_wakeup_status1::SLP_WAKEUP_STATUS1_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_status1;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](slp_wakeup_status2::R)."]
pub type SLP_WAKEUP_STATUS2 = crate::Reg<slp_wakeup_status2::SLP_WAKEUP_STATUS2_SPEC>;
#[doc = "need_des"]
pub mod slp_wakeup_status2;
#[doc = "need_des\n\nRead-write, reset value `0x32`. Fields: [`R`](hp_ck_poweron::R), [`W`](hp_ck_poweron::W)."]
pub type HP_CK_POWERON = crate::Reg<hp_ck_poweron::HP_CK_POWERON_SPEC>;
#[doc = "need_des"]
pub mod hp_ck_poweron;
#[doc = "need_des\n\nRead-write, reset value `0x0a0a`. Fields: [`R`](hp_ck_cntl::R), [`W`](hp_ck_cntl::W)."]
pub type HP_CK_CNTL = crate::Reg<hp_ck_cntl::HP_CK_CNTL_SPEC>;
#[doc = "need_des"]
pub mod hp_ck_cntl;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](por_status::R)."]
pub type POR_STATUS = crate::Reg<por_status::POR_STATUS_SPEC>;
#[doc = "need_des"]
pub mod por_status;
#[doc = "need_des\n\nRead-write, reset value `0x0800_0000`. Fields: [`R`](rf_pwc::R), [`W`](rf_pwc::W)."]
pub type RF_PWC = crate::Reg<rf_pwc::RF_PWC_SPEC>;
#[doc = "need_des"]
pub mod rf_pwc;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](backup_cfg::R), [`W`](backup_cfg::W)."]
pub type BACKUP_CFG = crate::Reg<backup_cfg::BACKUP_CFG_SPEC>;
#[doc = "need_des"]
pub mod backup_cfg;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "need_des"]
pub mod int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod int_clr;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_raw::R), [`W`](lp_int_raw::W)."]
pub type LP_INT_RAW = crate::Reg<lp_int_raw::LP_INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod lp_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_int_st::R)."]
pub type LP_INT_ST = crate::Reg<lp_int_st::LP_INT_ST_SPEC>;
#[doc = "need_des"]
pub mod lp_int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_ena::R), [`W`](lp_int_ena::W)."]
pub type LP_INT_ENA = crate::Reg<lp_int_ena::LP_INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod lp_int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](lp_int_clr::W)."]
pub type LP_INT_CLR = crate::Reg<lp_int_clr::LP_INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod lp_int_clr;
#[doc = "need_des\n\nRead-write, reset value `0x1ff0_0000`. Fields: [`R`](lp_cpu_pwr0::R), [`W`](lp_cpu_pwr0::W)."]
pub type LP_CPU_PWR0 = crate::Reg<lp_cpu_pwr0::LP_CPU_PWR0_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr0;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](lp_cpu_pwr1::W)."]
pub type LP_CPU_PWR1 = crate::Reg<lp_cpu_pwr1::LP_CPU_PWR1_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_cpu_pwr2::R), [`W`](lp_cpu_pwr2::W)."]
pub type LP_CPU_PWR2 = crate::Reg<lp_cpu_pwr2::LP_CPU_PWR2_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr2;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_cpu_pwr3::R)."]
pub type LP_CPU_PWR3 = crate::Reg<lp_cpu_pwr3::LP_CPU_PWR3_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr3;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_cpu_pwr4::R), [`W`](lp_cpu_pwr4::W)."]
pub type LP_CPU_PWR4 = crate::Reg<lp_cpu_pwr4::LP_CPU_PWR4_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr4;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_cpu_pwr5::R)."]
pub type LP_CPU_PWR5 = crate::Reg<lp_cpu_pwr5::LP_CPU_PWR5_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_pwr5;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](hp_lp_cpu_comm::W)."]
pub type HP_LP_CPU_COMM = crate::Reg<hp_lp_cpu_comm::HP_LP_CPU_COMM_SPEC>;
#[doc = "need_des"]
pub mod hp_lp_cpu_comm;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hp_regulator_cfg::R), [`W`](hp_regulator_cfg::W)."]
pub type HP_REGULATOR_CFG = crate::Reg<hp_regulator_cfg::HP_REGULATOR_CFG_SPEC>;
#[doc = "need_des"]
pub mod hp_regulator_cfg;
#[doc = "need_des\n\nRead-write, reset value `0x0210_0801`. Fields: [`R`](main_state::R), [`W`](main_state::W)."]
pub type MAIN_STATE = crate::Reg<main_state::MAIN_STATE_SPEC>;
#[doc = "need_des"]
pub mod main_state;
#[doc = "need_des\n\nRead-only, reset value `0x0080_2000`. Fields: [`R`](pwr_state::R)."]
pub type PWR_STATE = crate::Reg<pwr_state::PWR_STATE_SPEC>;
#[doc = "need_des"]
pub mod pwr_state;
#[doc = "need_des\n\nRead-only, reset value `0x8000_4000`. Fields: [`R`](clk_state0::R)."]
pub type CLK_STATE0 = crate::Reg<clk_state0::CLK_STATE0_SPEC>;
#[doc = "need_des"]
pub mod clk_state0;
#[doc = "need_des\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](clk_state1::R)."]
pub type CLK_STATE1 = crate::Reg<clk_state1::CLK_STATE1_SPEC>;
#[doc = "need_des"]
pub mod clk_state1;
#[doc = "need_des\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](clk_state2::R)."]
pub type CLK_STATE2 = crate::Reg<clk_state2::CLK_STATE2_SPEC>;
#[doc = "need_des"]
pub mod clk_state2;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0100`. Fields: [`R`](ext_ldo_p0_0p1a::R), [`W`](ext_ldo_p0_0p1a::W)."]
pub type EXT_LDO_P0_0P1A = crate::Reg<ext_ldo_p0_0p1a::EXT_LDO_P0_0P1A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p1a;
#[doc = "need_des\n\nRead-write, reset value `0xb100_0000`. Fields: [`R`](ext_ldo_p0_0p1a_ana::R), [`W`](ext_ldo_p0_0p1a_ana::W)."]
pub type EXT_LDO_P0_0P1A_ANA = crate::Reg<ext_ldo_p0_0p1a_ana::EXT_LDO_P0_0P1A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p1a_ana;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0000`. Fields: [`R`](ext_ldo_p0_0p2a::R), [`W`](ext_ldo_p0_0p2a::W)."]
pub type EXT_LDO_P0_0P2A = crate::Reg<ext_ldo_p0_0p2a::EXT_LDO_P0_0P2A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p2a;
#[doc = "need_des\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](ext_ldo_p0_0p2a_ana::R), [`W`](ext_ldo_p0_0p2a_ana::W)."]
pub type EXT_LDO_P0_0P2A_ANA = crate::Reg<ext_ldo_p0_0p2a_ana::EXT_LDO_P0_0P2A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p2a_ana;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0000`. Fields: [`R`](ext_ldo_p0_0p3a::R), [`W`](ext_ldo_p0_0p3a::W)."]
pub type EXT_LDO_P0_0P3A = crate::Reg<ext_ldo_p0_0p3a::EXT_LDO_P0_0P3A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p3a;
#[doc = "need_des\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](ext_ldo_p0_0p3a_ana::R), [`W`](ext_ldo_p0_0p3a_ana::W)."]
pub type EXT_LDO_P0_0P3A_ANA = crate::Reg<ext_ldo_p0_0p3a_ana::EXT_LDO_P0_0P3A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p0_0p3a_ana;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0000`. Fields: [`R`](ext_ldo_p1_0p1a::R), [`W`](ext_ldo_p1_0p1a::W)."]
pub type EXT_LDO_P1_0P1A = crate::Reg<ext_ldo_p1_0p1a::EXT_LDO_P1_0P1A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p1a;
#[doc = "need_des\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](ext_ldo_p1_0p1a_ana::R), [`W`](ext_ldo_p1_0p1a_ana::W)."]
pub type EXT_LDO_P1_0P1A_ANA = crate::Reg<ext_ldo_p1_0p1a_ana::EXT_LDO_P1_0P1A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p1a_ana;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0000`. Fields: [`R`](ext_ldo_p1_0p2a::R), [`W`](ext_ldo_p1_0p2a::W)."]
pub type EXT_LDO_P1_0P2A = crate::Reg<ext_ldo_p1_0p2a::EXT_LDO_P1_0P2A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p2a;
#[doc = "need_des\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](ext_ldo_p1_0p2a_ana::R), [`W`](ext_ldo_p1_0p2a_ana::W)."]
pub type EXT_LDO_P1_0P2A_ANA = crate::Reg<ext_ldo_p1_0p2a_ana::EXT_LDO_P1_0P2A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p2a_ana;
#[doc = "need_des\n\nRead-write, reset value `0x4020_0000`. Fields: [`R`](ext_ldo_p1_0p3a::R), [`W`](ext_ldo_p1_0p3a::W)."]
pub type EXT_LDO_P1_0P3A = crate::Reg<ext_ldo_p1_0p3a::EXT_LDO_P1_0P3A_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p3a;
#[doc = "need_des\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](ext_ldo_p1_0p3a_ana::R), [`W`](ext_ldo_p1_0p3a_ana::W)."]
pub type EXT_LDO_P1_0P3A_ANA = crate::Reg<ext_ldo_p1_0p3a_ana::EXT_LDO_P1_0P3A_ANA_SPEC>;
#[doc = "need_des"]
pub mod ext_ldo_p1_0p3a_ana;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_lv::R), [`W`](ext_wakeup_lv::W)."]
pub type EXT_WAKEUP_LV = crate::Reg<ext_wakeup_lv::EXT_WAKEUP_LV_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup_lv;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_sel::R), [`W`](ext_wakeup_sel::W)."]
pub type EXT_WAKEUP_SEL = crate::Reg<ext_wakeup_sel::EXT_WAKEUP_SEL_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup_sel;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](ext_wakeup_st::R)."]
pub type EXT_WAKEUP_ST = crate::Reg<ext_wakeup_st::EXT_WAKEUP_ST_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_cntl::R), [`W`](ext_wakeup_cntl::W)."]
pub type EXT_WAKEUP_CNTL = crate::Reg<ext_wakeup_cntl::EXT_WAKEUP_CNTL_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x03ff`. Fields: [`R`](sdio_wakeup_cntl::R), [`W`](sdio_wakeup_cntl::W)."]
pub type SDIO_WAKEUP_CNTL = crate::Reg<sdio_wakeup_cntl::SDIO_WAKEUP_CNTL_SPEC>;
#[doc = "need_des"]
pub mod sdio_wakeup_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x000f_0000`. Fields: [`R`](xtal_slp::R), [`W`](xtal_slp::W)."]
pub type XTAL_SLP = crate::Reg<xtal_slp::XTAL_SLP_SPEC>;
#[doc = "need_des"]
pub mod xtal_slp;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cpu_sw_stall::R), [`W`](cpu_sw_stall::W)."]
pub type CPU_SW_STALL = crate::Reg<cpu_sw_stall::CPU_SW_STALL_SPEC>;
#[doc = "need_des"]
pub mod cpu_sw_stall;
#[doc = "need_des\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](dcm_ctrl::R), [`W`](dcm_ctrl::W)."]
pub type DCM_CTRL = crate::Reg<dcm_ctrl::DCM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod dcm_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x004b_0205`. Fields: [`R`](dcm_wait_delay::R), [`W`](dcm_wait_delay::W)."]
pub type DCM_WAIT_DELAY = crate::Reg<dcm_wait_delay::DCM_WAIT_DELAY_SPEC>;
#[doc = "need_des"]
pub mod dcm_wait_delay;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](vddbat_cfg::R), [`W`](vddbat_cfg::W)."]
pub type VDDBAT_CFG = crate::Reg<vddbat_cfg::VDDBAT_CFG_SPEC>;
#[doc = "need_des"]
pub mod vddbat_cfg;
#[doc = "need_des\n\nRead-write, reset value `0x0019_0140`. Fields: [`R`](touch_pwr_cntl::R), [`W`](touch_pwr_cntl::W)."]
pub type TOUCH_PWR_CNTL = crate::Reg<touch_pwr_cntl::TOUCH_PWR_CNTL_SPEC>;
#[doc = "need_des"]
pub mod touch_pwr_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco::R), [`W`](rdn_eco::W)."]
pub type RDN_ECO = crate::Reg<rdn_eco::RDN_ECO_SPEC>;
#[doc = "need_des"]
pub mod rdn_eco;
#[doc = "need_des\n\nRead-write, reset value `0x1c`. Fields: [`R`](power_pd_hp_cpu_cntl::R), [`W`](power_pd_hp_cpu_cntl::W)."]
pub type POWER_PD_HP_CPU_CNTL = crate::Reg<power_pd_hp_cpu_cntl::POWER_PD_HP_CPU_CNTL_SPEC>;
#[doc = "need_des"]
pub mod power_pd_hp_cpu_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](power_pd_hp_cpu_mask::R), [`W`](power_pd_hp_cpu_mask::W)."]
pub type POWER_PD_HP_CPU_MASK = crate::Reg<power_pd_hp_cpu_mask::POWER_PD_HP_CPU_MASK_SPEC>;
#[doc = "need_des"]
pub mod power_pd_hp_cpu_mask;
#[doc = "need_des\n\nRead-write, reset value `0x0250_1030`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
