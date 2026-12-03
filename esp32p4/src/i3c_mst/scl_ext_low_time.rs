#[doc = "Register `SCL_EXT_LOW_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_EXT_LOW_TIME` writer"]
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
    pub fn reg_i3c_mst_ext_low_period1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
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
    pub fn reg_i3c_mst_ext_low_period1(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period2(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period3(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - NA"]
    #[inline(always)]
    pub fn reg_i3c_mst_ext_low_period4(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8> {
        <crate::FieldWriter<'_, SCL_EXT_LOW_TIME_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`SCL_EXT_LOW_TIME` register"]
pub struct SCL_EXT_LOW_TIME_SPEC;
unsafe impl crate::RegisterSpec for SCL_EXT_LOW_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
