#[doc = "Register `BLC_VALUE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLC_VALUE` writer"]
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
    #[doc = "Bits 0:7 - this field configures the black level of bottom right channel of bayer img"]
    #[inline(always)]
    pub fn blc_r3_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the black level of bottom left channel of bayer img"]
    #[inline(always)]
    pub fn blc_r2_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures the black level of top right channel of bayer img"]
    #[inline(always)]
    pub fn blc_r1_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures the black level of top left channel of bayer img"]
    #[inline(always)]
    pub fn blc_r0_value(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - this field configures the black level of bottom right channel of bayer img"]
    #[inline(always)]
    pub fn blc_r3_value(&mut self) -> crate::FieldWriter<'_, BLC_VALUE_SPEC, 8> {
        <crate::FieldWriter<'_, BLC_VALUE_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the black level of bottom left channel of bayer img"]
    #[inline(always)]
    pub fn blc_r2_value(&mut self) -> crate::FieldWriter<'_, BLC_VALUE_SPEC, 8> {
        <crate::FieldWriter<'_, BLC_VALUE_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures the black level of top right channel of bayer img"]
    #[inline(always)]
    pub fn blc_r1_value(&mut self) -> crate::FieldWriter<'_, BLC_VALUE_SPEC, 8> {
        <crate::FieldWriter<'_, BLC_VALUE_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures the black level of top left channel of bayer img"]
    #[inline(always)]
    pub fn blc_r0_value(&mut self) -> crate::FieldWriter<'_, BLC_VALUE_SPEC, 8> {
        <crate::FieldWriter<'_, BLC_VALUE_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`BLC_VALUE` register"]
pub struct BLC_VALUE_SPEC;
unsafe impl crate::RegisterSpec for BLC_VALUE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
