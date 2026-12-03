#[doc = "Register `CLK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK` writer"]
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
    #[doc = "Bit 0 - Configures whether to force power down eFuse SRAM.\\\\ 1: Force\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to force activate clock signal of eFuse SRAM.\\\\ 1: Force activate\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to force power up eFuse SRAM.\\\\ 1: Force\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether to force enable eFuse register configuration clock signal.\\\\ 1: Force\\\\ 0: The clock is enabled only during the reading and writing of registers\\\\"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to force power down eFuse SRAM.\\\\ 1: Force\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_force_pd(&mut self) -> crate::BitWriter<'_, CLK_SPEC> {
        <crate::BitWriter<'_, CLK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to force activate clock signal of eFuse SRAM.\\\\ 1: Force activate\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_clk_force_on(&mut self) -> crate::BitWriter<'_, CLK_SPEC> {
        <crate::BitWriter<'_, CLK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to force power up eFuse SRAM.\\\\ 1: Force\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn mem_force_pu(&mut self) -> crate::BitWriter<'_, CLK_SPEC> {
        <crate::BitWriter<'_, CLK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 16 - Configures whether to force enable eFuse register configuration clock signal.\\\\ 1: Force\\\\ 0: The clock is enabled only during the reading and writing of registers\\\\"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, CLK_SPEC> {
        <crate::BitWriter<'_, CLK_SPEC>>::new(self, 16)
    }
}
#[doc = "`CLK` register"]
pub struct CLK_SPEC;
unsafe impl crate::RegisterSpec for CLK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
