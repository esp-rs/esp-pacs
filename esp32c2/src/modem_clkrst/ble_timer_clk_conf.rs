#[doc = "Register `BLE_TIMER_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLE_TIMER_CLK_CONF` writer"]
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
    #[doc = "Bit 0 - ."]
    #[inline(always)]
    pub fn bletimer_use_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - ."]
    #[inline(always)]
    pub fn bletimer_clk_is_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ."]
    #[inline(always)]
    pub fn bletimer_use_xtal(&mut self) -> crate::BitWriter<'_, BLE_TIMER_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, BLE_TIMER_CLK_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ."]
    #[inline(always)]
    pub fn bletimer_clk_is_active(&mut self) -> crate::BitWriter<'_, BLE_TIMER_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, BLE_TIMER_CLK_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`BLE_TIMER_CLK_CONF` register"]
pub struct BLE_TIMER_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for BLE_TIMER_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
