#[doc = "Register `CORE_CLK_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_CLK_SEL` writer"]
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
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_rx_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 24:25 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_tx_clk_sel(&mut self) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2s_rx_clk_sel(&mut self) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_clk_sel(&mut self) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn lp_uart_clk_sel(&mut self) -> crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_CLK_SEL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CORE_CLK_SEL` register"]
pub struct CORE_CLK_SEL_SPEC;
unsafe impl crate::RegisterSpec for CORE_CLK_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
