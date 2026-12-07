#[doc = "Register `SAR_MEAS1_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS1_CTRL1` writer"]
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
    #[doc = "Bits 24:25 - no public"]
    #[inline(always)]
    pub fn force_xpd_amp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - no public"]
    #[inline(always)]
    pub fn amp_rst_fb_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - no public"]
    #[inline(always)]
    pub fn amp_short_ref_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - no public"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_force(&self) -> crate::FieldReader {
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
    #[doc = "Bits 24:25 - no public"]
    #[inline(always)]
    pub fn force_xpd_amp(&mut self) -> crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - no public"]
    #[inline(always)]
    pub fn amp_rst_fb_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - no public"]
    #[inline(always)]
    pub fn amp_short_ref_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - no public"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS1_CTRL1_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`SAR_MEAS1_CTRL1` register"]
pub struct SAR_MEAS1_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS1_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
