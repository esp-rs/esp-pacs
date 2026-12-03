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
    #[doc = "0x00 - config register for lpcpu power control"]
    #[inline(always)]
    pub const fn lpcpu_cfg(self) -> LPCPU_CFG {
        unsafe { <LPCPU_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - status register for LPCPU PWR"]
    #[inline(always)]
    pub const fn lpcpu_sts(self) -> LPCPU_STS {
        unsafe { <LPCPU_STS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ctrl register for lpcpu power control"]
    #[inline(always)]
    pub const fn lpcpu_ctrl(self) -> LPCPU_CTRL {
        unsafe { <LPCPU_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - wakeup source register for lpcpu"]
    #[inline(always)]
    pub const fn lpcpu_wakeup_src(self) -> LPCPU_WAKEUP_SRC {
        unsafe { <LPCPU_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - reject source register for lpcpu"]
    #[inline(always)]
    pub const fn lpcpu_reject_src(self) -> LPCPU_REJECT_SRC {
        unsafe { <LPCPU_REJECT_SRC>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - wakeup cause register for lpcpu"]
    #[inline(always)]
    pub const fn lpcpu_wakeup_cause(self) -> LPCPU_WAKEUP_CAUSE {
        unsafe { <LPCPU_WAKEUP_CAUSE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - reject cause register for lpcpu"]
    #[inline(always)]
    pub const fn lpcpu_reject_cause(self) -> LPCPU_REJECT_CAUSE {
        unsafe { <LPCPU_REJECT_CAUSE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - cause clear register for lpcpu"]
    #[inline(always)]
    pub const fn lpcpu_cause_clr(self) -> LPCPU_CAUSE_CLR {
        unsafe { <LPCPU_CAUSE_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - config register for apsys pwr and clk mode"]
    #[inline(always)]
    pub const fn appwr_pwr_cfg(self) -> APPWR_PWR_CFG {
        unsafe { <APPWR_PWR_CFG>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - config register for apsys pwr and clk mode"]
    #[inline(always)]
    pub const fn appwr_clk_cfg(self) -> APPWR_CLK_CFG {
        unsafe { <APPWR_CLK_CFG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - config register for apsys pwr"]
    #[inline(always)]
    pub const fn appwr_cfg(self) -> APPWR_CFG {
        unsafe { <APPWR_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - status register for apsys pwr"]
    #[inline(always)]
    pub const fn appwr_sts(self) -> APPWR_STS {
        unsafe { <APPWR_STS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - ctrl register for appwr power control"]
    #[inline(always)]
    pub const fn appwr_ctrl(self) -> APPWR_CTRL {
        unsafe { <APPWR_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - wakeup source register for appwr"]
    #[inline(always)]
    pub const fn appwr_wakeup_src(self) -> APPWR_WAKEUP_SRC {
        unsafe { <APPWR_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - reject source register for appwr"]
    #[inline(always)]
    pub const fn appwr_reject_src(self) -> APPWR_REJECT_SRC {
        unsafe { <APPWR_REJECT_SRC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - wakeup cause register for appwr"]
    #[inline(always)]
    pub const fn appwr_wakeup_cause(self) -> APPWR_WAKEUP_CAUSE {
        unsafe { <APPWR_WAKEUP_CAUSE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - reject cause register for appwr"]
    #[inline(always)]
    pub const fn appwr_reject_cause(self) -> APPWR_REJECT_CAUSE {
        unsafe { <APPWR_REJECT_CAUSE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - cause clear register for appwr"]
    #[inline(always)]
    pub const fn appwr_cause_clr(self) -> APPWR_CAUSE_CLR {
        unsafe { <APPWR_CAUSE_CLR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - ctrl register for wifi power control"]
    #[inline(always)]
    pub const fn wifi_ctrl(self) -> WIFI_CTRL {
        unsafe { <WIFI_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - wakeup source register for wifi"]
    #[inline(always)]
    pub const fn wifi_wakeup_src(self) -> WIFI_WAKEUP_SRC {
        unsafe { <WIFI_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ctrl register for ble power control"]
    #[inline(always)]
    pub const fn ble_ctrl(self) -> BLE_CTRL {
        unsafe { <BLE_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - wakeup source register for ble"]
    #[inline(always)]
    pub const fn ble_wakeup_src(self) -> BLE_WAKEUP_SRC {
        unsafe { <BLE_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - ctrl register for zb power control"]
    #[inline(always)]
    pub const fn zb_ctrl(self) -> ZB_CTRL {
        unsafe { <ZB_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - wakeup source register for zb"]
    #[inline(always)]
    pub const fn zb_wakeup_src(self) -> ZB_WAKEUP_SRC {
        unsafe { <ZB_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ctrl register for modempwr power control"]
    #[inline(always)]
    pub const fn modempwr_ctrl(self) -> MODEMPWR_CTRL {
        unsafe { <MODEMPWR_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - wakeup source register for modempwr"]
    #[inline(always)]
    pub const fn modempwr_wakeup_src(self) -> MODEMPWR_WAKEUP_SRC {
        unsafe { <MODEMPWR_WAKEUP_SRC>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - used for future potential eco, others don't care"]
    #[inline(always)]
    pub const fn peri_pad_wake_slp_en(self) -> PERI_PAD_WAKE_SLP_EN {
        unsafe { <PERI_PAD_WAKE_SLP_EN>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - ctrl register for touch power control"]
    #[inline(always)]
    pub const fn touch_ctrl(self) -> TOUCH_CTRL {
        unsafe { <TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - ctrl register for touch power control"]
    #[inline(always)]
    pub const fn touch_cfg(self) -> TOUCH_CFG {
        unsafe { <TOUCH_CFG>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - status register for TOUCH PWR"]
    #[inline(always)]
    pub const fn touch_sts(self) -> TOUCH_STS {
        unsafe { <TOUCH_STS>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - ctrl register for cali power control"]
    #[inline(always)]
    pub const fn cali_ctrl(self) -> CALI_CTRL {
        unsafe { <CALI_CTRL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - status register for CALI PWR"]
    #[inline(always)]
    pub const fn cali_sts(self) -> CALI_STS {
        unsafe { <CALI_STS>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - ctrl register for lpcpu power clock mode control"]
    #[inline(always)]
    pub const fn lpperi_pwr_clk_cfg(self) -> LPPERI_PWR_CLK_CFG {
        unsafe { <LPPERI_PWR_CLK_CFG>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - ctrl register for lpperi power control"]
    #[inline(always)]
    pub const fn lpperi_ctrl(self) -> LPPERI_CTRL {
        unsafe { <LPPERI_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - config register for lppad hold signal"]
    #[inline(always)]
    pub const fn lp_pad_cfg(self) -> LP_PAD_CFG {
        unsafe { <LP_PAD_CFG>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - config register for cnntpad hold signal"]
    #[inline(always)]
    pub const fn cnnt_pad_cfg(self) -> CNNT_PAD_CFG {
        unsafe { <CNNT_PAD_CFG>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - config register for hppad hold signal"]
    #[inline(always)]
    pub const fn hp_pad_cfg(self) -> HP_PAD_CFG {
        unsafe { <HP_PAD_CFG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - need_des"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - need_des"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
}
#[doc = "config register for lpcpu power control\n\nRead-write, reset value `0x0700`. Fields: [`R`](lpcpu_cfg::R), [`W`](lpcpu_cfg::W)."]
pub type LPCPU_CFG = crate::Reg<lpcpu_cfg::LPCPU_CFG_SPEC>;
#[doc = "config register for lpcpu power control"]
pub mod lpcpu_cfg;
#[doc = "status register for LPCPU PWR\n\nRead-only, reset value `0x04`. Fields: [`R`](lpcpu_sts::R)."]
pub type LPCPU_STS = crate::Reg<lpcpu_sts::LPCPU_STS_SPEC>;
#[doc = "status register for LPCPU PWR"]
pub mod lpcpu_sts;
#[doc = "ctrl register for lpcpu power control\n\nRead-write, reset value `0`. Fields: [`R`](lpcpu_ctrl::R), [`W`](lpcpu_ctrl::W)."]
pub type LPCPU_CTRL = crate::Reg<lpcpu_ctrl::LPCPU_CTRL_SPEC>;
#[doc = "ctrl register for lpcpu power control"]
pub mod lpcpu_ctrl;
#[doc = "wakeup source register for lpcpu\n\nRead-write, reset value `0`. Fields: [`R`](lpcpu_wakeup_src::R), [`W`](lpcpu_wakeup_src::W)."]
pub type LPCPU_WAKEUP_SRC = crate::Reg<lpcpu_wakeup_src::LPCPU_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for lpcpu"]
pub mod lpcpu_wakeup_src;
#[doc = "reject source register for lpcpu\n\nRead-write, reset value `0`. Fields: [`R`](lpcpu_reject_src::R), [`W`](lpcpu_reject_src::W)."]
pub type LPCPU_REJECT_SRC = crate::Reg<lpcpu_reject_src::LPCPU_REJECT_SRC_SPEC>;
#[doc = "reject source register for lpcpu"]
pub mod lpcpu_reject_src;
#[doc = "wakeup cause register for lpcpu\n\nRead-only, reset value `0`. Fields: [`R`](lpcpu_wakeup_cause::R)."]
pub type LPCPU_WAKEUP_CAUSE = crate::Reg<lpcpu_wakeup_cause::LPCPU_WAKEUP_CAUSE_SPEC>;
#[doc = "wakeup cause register for lpcpu"]
pub mod lpcpu_wakeup_cause;
#[doc = "reject cause register for lpcpu\n\nRead-only, reset value `0`. Fields: [`R`](lpcpu_reject_cause::R)."]
pub type LPCPU_REJECT_CAUSE = crate::Reg<lpcpu_reject_cause::LPCPU_REJECT_CAUSE_SPEC>;
#[doc = "reject cause register for lpcpu"]
pub mod lpcpu_reject_cause;
#[doc = "cause clear register for lpcpu\n\nWrite-only, reset value `0`. Fields: [`W`](lpcpu_cause_clr::W)."]
pub type LPCPU_CAUSE_CLR = crate::Reg<lpcpu_cause_clr::LPCPU_CAUSE_CLR_SPEC>;
#[doc = "cause clear register for lpcpu"]
pub mod lpcpu_cause_clr;
#[doc = "config register for apsys pwr and clk mode\n\nRead-write, reset value `0xaaaa`. Fields: [`R`](appwr_pwr_cfg::R), [`W`](appwr_pwr_cfg::W)."]
pub type APPWR_PWR_CFG = crate::Reg<appwr_pwr_cfg::APPWR_PWR_CFG_SPEC>;
#[doc = "config register for apsys pwr and clk mode"]
pub mod appwr_pwr_cfg;
#[doc = "config register for apsys pwr and clk mode\n\nRead-write, reset value `0xffff`. Fields: [`R`](appwr_clk_cfg::R), [`W`](appwr_clk_cfg::W)."]
pub type APPWR_CLK_CFG = crate::Reg<appwr_clk_cfg::APPWR_CLK_CFG_SPEC>;
#[doc = "config register for apsys pwr and clk mode"]
pub mod appwr_clk_cfg;
#[doc = "config register for apsys pwr\n\nRead-write, reset value `0x0008_0000`. Fields: [`R`](appwr_cfg::R), [`W`](appwr_cfg::W)."]
pub type APPWR_CFG = crate::Reg<appwr_cfg::APPWR_CFG_SPEC>;
#[doc = "config register for apsys pwr"]
pub mod appwr_cfg;
#[doc = "status register for apsys pwr\n\nRead-only, reset value `0x06`. Fields: [`R`](appwr_sts::R)."]
pub type APPWR_STS = crate::Reg<appwr_sts::APPWR_STS_SPEC>;
#[doc = "status register for apsys pwr"]
pub mod appwr_sts;
#[doc = "ctrl register for appwr power control\n\nRead-write, reset value `0`. Fields: [`R`](appwr_ctrl::R), [`W`](appwr_ctrl::W)."]
pub type APPWR_CTRL = crate::Reg<appwr_ctrl::APPWR_CTRL_SPEC>;
#[doc = "ctrl register for appwr power control"]
pub mod appwr_ctrl;
#[doc = "wakeup source register for appwr\n\nRead-write, reset value `0`. Fields: [`R`](appwr_wakeup_src::R), [`W`](appwr_wakeup_src::W)."]
pub type APPWR_WAKEUP_SRC = crate::Reg<appwr_wakeup_src::APPWR_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for appwr"]
pub mod appwr_wakeup_src;
#[doc = "reject source register for appwr\n\nRead-write, reset value `0`. Fields: [`R`](appwr_reject_src::R), [`W`](appwr_reject_src::W)."]
pub type APPWR_REJECT_SRC = crate::Reg<appwr_reject_src::APPWR_REJECT_SRC_SPEC>;
#[doc = "reject source register for appwr"]
pub mod appwr_reject_src;
#[doc = "wakeup cause register for appwr\n\nRead-only, reset value `0`. Fields: [`R`](appwr_wakeup_cause::R)."]
pub type APPWR_WAKEUP_CAUSE = crate::Reg<appwr_wakeup_cause::APPWR_WAKEUP_CAUSE_SPEC>;
#[doc = "wakeup cause register for appwr"]
pub mod appwr_wakeup_cause;
#[doc = "reject cause register for appwr\n\nRead-only, reset value `0`. Fields: [`R`](appwr_reject_cause::R)."]
pub type APPWR_REJECT_CAUSE = crate::Reg<appwr_reject_cause::APPWR_REJECT_CAUSE_SPEC>;
#[doc = "reject cause register for appwr"]
pub mod appwr_reject_cause;
#[doc = "cause clear register for appwr\n\nWrite-only, reset value `0`. Fields: [`W`](appwr_cause_clr::W)."]
pub type APPWR_CAUSE_CLR = crate::Reg<appwr_cause_clr::APPWR_CAUSE_CLR_SPEC>;
#[doc = "cause clear register for appwr"]
pub mod appwr_cause_clr;
#[doc = "ctrl register for wifi power control\n\nWrite-only, reset value `0`. Fields: [`W`](wifi_ctrl::W)."]
pub type WIFI_CTRL = crate::Reg<wifi_ctrl::WIFI_CTRL_SPEC>;
#[doc = "ctrl register for wifi power control"]
pub mod wifi_ctrl;
#[doc = "wakeup source register for wifi\n\nRead-write, reset value `0`. Fields: [`R`](wifi_wakeup_src::R), [`W`](wifi_wakeup_src::W)."]
pub type WIFI_WAKEUP_SRC = crate::Reg<wifi_wakeup_src::WIFI_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for wifi"]
pub mod wifi_wakeup_src;
#[doc = "ctrl register for ble power control\n\nWrite-only, reset value `0`. Fields: [`W`](ble_ctrl::W)."]
pub type BLE_CTRL = crate::Reg<ble_ctrl::BLE_CTRL_SPEC>;
#[doc = "ctrl register for ble power control"]
pub mod ble_ctrl;
#[doc = "wakeup source register for ble\n\nRead-write, reset value `0`. Fields: [`R`](ble_wakeup_src::R), [`W`](ble_wakeup_src::W)."]
pub type BLE_WAKEUP_SRC = crate::Reg<ble_wakeup_src::BLE_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for ble"]
pub mod ble_wakeup_src;
#[doc = "ctrl register for zb power control\n\nWrite-only, reset value `0`. Fields: [`W`](zb_ctrl::W)."]
pub type ZB_CTRL = crate::Reg<zb_ctrl::ZB_CTRL_SPEC>;
#[doc = "ctrl register for zb power control"]
pub mod zb_ctrl;
#[doc = "wakeup source register for zb\n\nRead-write, reset value `0`. Fields: [`R`](zb_wakeup_src::R), [`W`](zb_wakeup_src::W)."]
pub type ZB_WAKEUP_SRC = crate::Reg<zb_wakeup_src::ZB_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for zb"]
pub mod zb_wakeup_src;
#[doc = "ctrl register for modempwr power control\n\nWrite-only, reset value `0`. Fields: [`W`](modempwr_ctrl::W)."]
pub type MODEMPWR_CTRL = crate::Reg<modempwr_ctrl::MODEMPWR_CTRL_SPEC>;
#[doc = "ctrl register for modempwr power control"]
pub mod modempwr_ctrl;
#[doc = "wakeup source register for modempwr\n\nRead-write, reset value `0`. Fields: [`R`](modempwr_wakeup_src::R), [`W`](modempwr_wakeup_src::W)."]
pub type MODEMPWR_WAKEUP_SRC = crate::Reg<modempwr_wakeup_src::MODEMPWR_WAKEUP_SRC_SPEC>;
#[doc = "wakeup source register for modempwr"]
pub mod modempwr_wakeup_src;
#[doc = "used for future potential eco, others don't care\n\nRead-write, reset value `0`. Fields: [`R`](peri_pad_wake_slp_en::R), [`W`](peri_pad_wake_slp_en::W)."]
pub type PERI_PAD_WAKE_SLP_EN = crate::Reg<peri_pad_wake_slp_en::PERI_PAD_WAKE_SLP_EN_SPEC>;
#[doc = "used for future potential eco, others don't care"]
pub mod peri_pad_wake_slp_en;
#[doc = "ctrl register for touch power control\n\nWrite-only, reset value `0`. Fields: [`W`](touch_ctrl::W)."]
pub type TOUCH_CTRL = crate::Reg<touch_ctrl::TOUCH_CTRL_SPEC>;
#[doc = "ctrl register for touch power control"]
pub mod touch_ctrl;
#[doc = "ctrl register for touch power control\n\nRead-write, reset value `0x64`. Fields: [`R`](touch_cfg::R), [`W`](touch_cfg::W)."]
pub type TOUCH_CFG = crate::Reg<touch_cfg::TOUCH_CFG_SPEC>;
#[doc = "ctrl register for touch power control"]
pub mod touch_cfg;
#[doc = "status register for TOUCH PWR\n\nRead-only, reset value `0x04`. Fields: [`R`](touch_sts::R)."]
pub type TOUCH_STS = crate::Reg<touch_sts::TOUCH_STS_SPEC>;
#[doc = "status register for TOUCH PWR"]
pub mod touch_sts;
#[doc = "ctrl register for cali power control\n\nWrite-only, reset value `0`. Fields: [`W`](cali_ctrl::W)."]
pub type CALI_CTRL = crate::Reg<cali_ctrl::CALI_CTRL_SPEC>;
#[doc = "ctrl register for cali power control"]
pub mod cali_ctrl;
#[doc = "status register for CALI PWR\n\nRead-only, reset value `0x04`. Fields: [`R`](cali_sts::R)."]
pub type CALI_STS = crate::Reg<cali_sts::CALI_STS_SPEC>;
#[doc = "status register for CALI PWR"]
pub mod cali_sts;
#[doc = "ctrl register for lpcpu power clock mode control\n\nRead-write, reset value `0x0b`. Fields: [`R`](lpperi_pwr_clk_cfg::R), [`W`](lpperi_pwr_clk_cfg::W)."]
pub type LPPERI_PWR_CLK_CFG = crate::Reg<lpperi_pwr_clk_cfg::LPPERI_PWR_CLK_CFG_SPEC>;
#[doc = "ctrl register for lpcpu power clock mode control"]
pub mod lpperi_pwr_clk_cfg;
#[doc = "ctrl register for lpperi power control\n\nRead-write, reset value `0x01`. Fields: [`R`](lpperi_ctrl::R), [`W`](lpperi_ctrl::W)."]
pub type LPPERI_CTRL = crate::Reg<lpperi_ctrl::LPPERI_CTRL_SPEC>;
#[doc = "ctrl register for lpperi power control"]
pub mod lpperi_ctrl;
#[doc = "config register for lppad hold signal\n\nRead-write, reset value `0`. Fields: [`R`](lp_pad_cfg::R), [`W`](lp_pad_cfg::W)."]
pub type LP_PAD_CFG = crate::Reg<lp_pad_cfg::LP_PAD_CFG_SPEC>;
#[doc = "config register for lppad hold signal"]
pub mod lp_pad_cfg;
#[doc = "config register for cnntpad hold signal\n\nRead-write, reset value `0`. Fields: [`R`](cnnt_pad_cfg::R), [`W`](cnnt_pad_cfg::W)."]
pub type CNNT_PAD_CFG = crate::Reg<cnnt_pad_cfg::CNNT_PAD_CFG_SPEC>;
#[doc = "config register for cnntpad hold signal"]
pub mod cnnt_pad_cfg;
#[doc = "config register for hppad hold signal\n\nRead-write, reset value `0`. Fields: [`R`](hp_pad_cfg::R), [`W`](hp_pad_cfg::W)."]
pub type HP_PAD_CFG = crate::Reg<hp_pad_cfg::HP_PAD_CFG_SPEC>;
#[doc = "config register for hppad hold signal"]
pub mod hp_pad_cfg;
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
#[doc = "need_des\n\nRead-write, reset value `0x0025_0718`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "need_des"]
pub mod ver_date;
