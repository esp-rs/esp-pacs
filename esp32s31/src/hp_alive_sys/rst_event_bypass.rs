#[doc = "Register `RST_EVENT_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RST_EVENT_BYPASS` writer"]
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
    #[doc = "Bit 0 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmapb(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmsys(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn clkrst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn clkrst_reg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn iomux(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set 1 to lock reset event bypass configuration"]
    #[inline(always)]
    pub fn rst_bypass_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmapb(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmsys(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn icmcpu(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn clkrst(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn clkrst_reg(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set 1 to bypass none-power_on reset source"]
    #[inline(always)]
    pub fn iomux(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set 1 to lock reset event bypass configuration"]
    #[inline(always)]
    pub fn rst_bypass_lock(&mut self) -> crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RST_EVENT_BYPASS_SPEC>>::new(self, 6)
    }
}
#[doc = "`RST_EVENT_BYPASS` register"]
pub struct RST_EVENT_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for RST_EVENT_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
