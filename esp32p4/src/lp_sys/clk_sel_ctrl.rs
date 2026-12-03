#[doc = "Register `CLK_SEL_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_SEL_CTRL` writer"]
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
    #[doc = "Bit 16 - reserved"]
    #[inline(always)]
    pub fn ena_sw_sel_sys_clk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reserved"]
    #[inline(always)]
    pub fn sw_sys_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 16 - reserved"]
    #[inline(always)]
    pub fn ena_sw_sel_sys_clk(&mut self) -> crate::BitWriter<'_, CLK_SEL_CTRL_SPEC> {
        <crate::BitWriter<'_, CLK_SEL_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - reserved"]
    #[inline(always)]
    pub fn sw_sys_clk_src_sel(&mut self) -> crate::BitWriter<'_, CLK_SEL_CTRL_SPEC> {
        <crate::BitWriter<'_, CLK_SEL_CTRL_SPEC>>::new(self, 17)
    }
}
#[doc = "`CLK_SEL_CTRL` register"]
pub struct CLK_SEL_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CLK_SEL_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
