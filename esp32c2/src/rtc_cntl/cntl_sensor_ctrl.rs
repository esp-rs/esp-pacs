#[doc = "Register `CNTL_SENSOR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNTL_SENSOR_CTRL` writer"]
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
    #[doc = "Bits 27:29 - Need add desc"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - Need add desc"]
    #[inline(always)]
    pub fn force_xpd_sar(&self) -> crate::FieldReader {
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
    #[doc = "Bits 27:29 - Need add desc"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&mut self) -> crate::FieldWriter<'_, CNTL_SENSOR_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_SENSOR_CTRL_SPEC, 3>>::new(self, 27)
    }
    #[doc = "Bits 30:31 - Need add desc"]
    #[inline(always)]
    pub fn force_xpd_sar(&mut self) -> crate::FieldWriter<'_, CNTL_SENSOR_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CNTL_SENSOR_CTRL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CNTL_SENSOR_CTRL` register"]
pub struct CNTL_SENSOR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CNTL_SENSOR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
