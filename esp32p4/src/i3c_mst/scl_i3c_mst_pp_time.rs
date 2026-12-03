#[doc = "Register `SCL_I3C_MST_PP_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_I3C_MST_PP_TIME` writer"]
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
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_pp_low_period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_pp_high_period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_pp_low_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I3C_MST_PP_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_I3C_MST_PP_TIME_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_pp_high_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I3C_MST_PP_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_I3C_MST_PP_TIME_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`SCL_I3C_MST_PP_TIME` register"]
pub struct SCL_I3C_MST_PP_TIME_SPEC;
unsafe impl crate::RegisterSpec for SCL_I3C_MST_PP_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0005_0005;
}
