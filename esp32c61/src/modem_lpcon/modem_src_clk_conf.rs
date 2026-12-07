#[doc = "Register `MODEM_SRC_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_SRC_CLK_CONF` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_modem_aon_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modem_pwr_clk_src_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_modem_aon_force(&mut self) -> crate::FieldWriter<'_, MODEM_SRC_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MODEM_SRC_CLK_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modem_pwr_clk_src_fo(&mut self) -> crate::BitWriter<'_, MODEM_SRC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_SRC_CLK_CONF_SPEC>>::new(self, 2)
    }
}
#[doc = "`MODEM_SRC_CLK_CONF` register"]
pub struct MODEM_SRC_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for MODEM_SRC_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
