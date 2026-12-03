#[doc = "Register `DEVICE_TABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEVICE_TABLE` writer"]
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
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn reg_dct_daa_init_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - NA"]
    #[inline(always)]
    pub fn reg_dat_daa_init_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - NA"]
    #[inline(always)]
    pub fn present_dct_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - NA"]
    #[inline(always)]
    pub fn present_dat_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn reg_dct_daa_init_index(&mut self) -> crate::FieldWriter<'_, DEVICE_TABLE_SPEC, 4> {
        <crate::FieldWriter<'_, DEVICE_TABLE_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - NA"]
    #[inline(always)]
    pub fn reg_dat_daa_init_index(&mut self) -> crate::FieldWriter<'_, DEVICE_TABLE_SPEC, 4> {
        <crate::FieldWriter<'_, DEVICE_TABLE_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`DEVICE_TABLE` register"]
pub struct DEVICE_TABLE_SPEC;
unsafe impl crate::RegisterSpec for DEVICE_TABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
