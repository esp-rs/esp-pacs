#[doc = "Register `XTAL32K` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTAL32K` writer"]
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
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn rtc_sel_power_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:24 - Configures DRES"]
    #[inline(always)]
    pub fn dres_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - Configures DGM"]
    #[inline(always)]
    pub fn dgm_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bit 28 - Configures DBUF"]
    #[inline(always)]
    pub fn dbuf_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - Configures DAC"]
    #[inline(always)]
    pub fn dac_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn rtc_sel_power_xtal32k(&mut self) -> crate::BitWriter<'_, XTAL32K_SPEC> {
        <crate::BitWriter<'_, XTAL32K_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:24 - Configures DRES"]
    #[inline(always)]
    pub fn dres_xtal32k(&mut self) -> crate::FieldWriter<'_, XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, XTAL32K_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bits 25:27 - Configures DGM"]
    #[inline(always)]
    pub fn dgm_xtal32k(&mut self) -> crate::FieldWriter<'_, XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, XTAL32K_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bit 28 - Configures DBUF"]
    #[inline(always)]
    pub fn dbuf_xtal32k(&mut self) -> crate::BitWriter<'_, XTAL32K_SPEC> {
        <crate::BitWriter<'_, XTAL32K_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:31 - Configures DAC"]
    #[inline(always)]
    pub fn dac_xtal32k(&mut self) -> crate::FieldWriter<'_, XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, XTAL32K_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`XTAL32K` register"]
pub struct XTAL32K_SPEC;
unsafe impl crate::RegisterSpec for XTAL32K_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x66c0_0000;
}
