#[doc = "Register `CLK_TO_HP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_TO_HP` writer"]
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
    #[doc = "Bit 28 - Configures the clk gate of XTAL32K_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures the clk gate of RC_SLOW_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_sosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures the clk gate of RC32K_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_osc32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures the clk gate of RC_FAST_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_fosc(&self) -> crate::BitReader {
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
    #[doc = "Bit 28 - Configures the clk gate of XTAL32K_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_xtal32k(&mut self) -> crate::BitWriter<'_, CLK_TO_HP_SPEC> {
        <crate::BitWriter<'_, CLK_TO_HP_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures the clk gate of RC_SLOW_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_sosc(&mut self) -> crate::BitWriter<'_, CLK_TO_HP_SPEC> {
        <crate::BitWriter<'_, CLK_TO_HP_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures the clk gate of RC32K_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_osc32k(&mut self) -> crate::BitWriter<'_, CLK_TO_HP_SPEC> {
        <crate::BitWriter<'_, CLK_TO_HP_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures the clk gate of RC_FAST_CLK to HP system 0: The clk could not pass to HP system 1: The clk could pass to HP system"]
    #[inline(always)]
    pub fn icg_hp_fosc(&mut self) -> crate::BitWriter<'_, CLK_TO_HP_SPEC> {
        <crate::BitWriter<'_, CLK_TO_HP_SPEC>>::new(self, 31)
    }
}
#[doc = "`CLK_TO_HP` register"]
pub struct CLK_TO_HP_SPEC;
unsafe impl crate::RegisterSpec for CLK_TO_HP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf000_0000;
}
