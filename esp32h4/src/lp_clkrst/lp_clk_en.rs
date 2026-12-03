#[doc = "Register `LP_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CLK_EN` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 27 - Configures the clock gate to RTC_BLE_TIMER_APB_CLK 0: Invalid. The clock gate controlled 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn rtc_ble_timer_apb_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures the clock gate to TOTAL_EFUSE_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn total_core_efuse_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures the clock gate to CORE_EFUSE_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn aon_core_efuse_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures the clock gate to TOUCH_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn aon_touch_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures the clock gate to LP_FAST_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn fast_ori_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 27 - Configures the clock gate to RTC_BLE_TIMER_APB_CLK 0: Invalid. The clock gate controlled 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn rtc_ble_timer_apb_gate(&mut self) -> crate::BitWriter<'_, LP_CLK_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures the clock gate to TOTAL_EFUSE_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn total_core_efuse_gate(&mut self) -> crate::BitWriter<'_, LP_CLK_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_EN_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures the clock gate to CORE_EFUSE_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn aon_core_efuse_gate(&mut self) -> crate::BitWriter<'_, LP_CLK_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_EN_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures the clock gate to TOUCH_AON_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn aon_touch_gate(&mut self) -> crate::BitWriter<'_, LP_CLK_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_EN_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures the clock gate to LP_FAST_CLK 0: Invalid. The clock gate controlled by hardware fsm 1: Force the clk pass clock gate"]
    #[inline(always)]
    pub fn fast_ori_gate(&mut self) -> crate::BitWriter<'_, LP_CLK_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_EN_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_CLK_EN` register"]
pub struct LP_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for LP_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7800_0000;
}
