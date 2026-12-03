#[doc = "Register `PERI_CLK_CTRL12` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL12` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:16 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x01ff) as u16)
    }
    #[doc = "Bits 17:25 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_n(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:16 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_x(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 9, u16>>::new(self, 8)
    }
    #[doc = "Bits 17:25 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_div_y(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL12_SPEC, 9, u16>>::new(self, 17)
    }
}
#[doc = "`PERI_CLK_CTRL12` register"]
pub struct PERI_CLK_CTRL12_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL12_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
