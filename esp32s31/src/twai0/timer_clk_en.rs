#[doc = "Register `TIMER_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_CLK_EN` writer"]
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
    #[doc = "Bit 0 - Set this bit to force enable TWAIFD register configuration clock signal."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to force enable TWAIFD RX buffer ram clock signal."]
    #[inline(always)]
    pub fn force_rxbuf_mem_clk_on(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to force enable TWAIFD register configuration clock signal."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, TIMER_CLK_EN_SPEC> {
        <crate::BitWriter<'_, TIMER_CLK_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to force enable TWAIFD RX buffer ram clock signal."]
    #[inline(always)]
    pub fn force_rxbuf_mem_clk_on(&mut self) -> crate::BitWriter<'_, TIMER_CLK_EN_SPEC> {
        <crate::BitWriter<'_, TIMER_CLK_EN_SPEC>>::new(self, 1)
    }
}
#[doc = "`TIMER_CLK_EN` register"]
pub struct TIMER_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
