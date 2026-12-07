#[doc = "Register `SAR_POWER_XPD_SAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_POWER_XPD_SAR` writer"]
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
    #[doc = "Bits 29:30 - force power on/off saradc"]
    #[inline(always)]
    pub fn force_xpd_sar(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - no public"]
    #[inline(always)]
    pub fn sarclk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 29:30 - force power on/off saradc"]
    #[inline(always)]
    pub fn force_xpd_sar(&mut self) -> crate::FieldWriter<'_, SAR_POWER_XPD_SAR_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_POWER_XPD_SAR_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - no public"]
    #[inline(always)]
    pub fn sarclk_en(&mut self) -> crate::BitWriter<'_, SAR_POWER_XPD_SAR_SPEC> {
        <crate::BitWriter<'_, SAR_POWER_XPD_SAR_SPEC>>::new(self, 31)
    }
}
#[doc = "`SAR_POWER_XPD_SAR` register"]
pub struct SAR_POWER_XPD_SAR_SPEC;
unsafe impl crate::RegisterSpec for SAR_POWER_XPD_SAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
