#[doc = "Register `MSPI_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MSPI_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable mspi clock, include mspi pll clock"]
    #[inline(always)]
    pub fn mspi_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 0 to reset mspi module"]
    #[inline(always)]
    pub fn mspi_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable mspi pll clock"]
    #[inline(always)]
    pub fn mspi_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - set this field to select clock-source."]
    #[inline(always)]
    pub fn mspi_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Query this field after reset mspi module"]
    #[inline(always)]
    pub fn mspi_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable mspi clock, include mspi pll clock"]
    #[inline(always)]
    pub fn mspi_clk_en(&mut self) -> crate::BitWriter<'_, MSPI_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 0 to reset mspi module"]
    #[inline(always)]
    pub fn mspi_rst_en(&mut self) -> crate::BitWriter<'_, MSPI_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable mspi pll clock"]
    #[inline(always)]
    pub fn mspi_pll_clk_en(&mut self) -> crate::BitWriter<'_, MSPI_CONF_SPEC> {
        <crate::BitWriter<'_, MSPI_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - set this field to select clock-source."]
    #[inline(always)]
    pub fn mspi_clk_sel(&mut self) -> crate::FieldWriter<'_, MSPI_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MSPI_CONF_SPEC, 2>>::new(self, 3)
    }
}
#[doc = "`MSPI_CONF` register"]
pub struct MSPI_CONF_SPEC;
unsafe impl crate::RegisterSpec for MSPI_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x25;
}
