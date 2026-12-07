#[doc = "Register `BTVERSION` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BTVERSION` writer"]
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
    #[doc = "Bits 0:7 - BR/EDR Core Build number"]
    #[inline(always)]
    pub fn build(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - BR/EDR Core Upgrade number"]
    #[inline(always)]
    pub fn upg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - BR/EDR Core version Major release number"]
    #[inline(always)]
    pub fn rel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - BR/EDR Core Type (This corresponds to Bluetooth Assigned Numbers document, Core specification versions section)"]
    #[inline(always)]
    pub fn typ(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - BR/EDR Core Build number"]
    #[inline(always)]
    pub fn build(&mut self) -> crate::FieldWriter<'_, BTVERSION_SPEC, 8> {
        <crate::FieldWriter<'_, BTVERSION_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - BR/EDR Core Upgrade number"]
    #[inline(always)]
    pub fn upg(&mut self) -> crate::FieldWriter<'_, BTVERSION_SPEC, 8> {
        <crate::FieldWriter<'_, BTVERSION_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - BR/EDR Core version Major release number"]
    #[inline(always)]
    pub fn rel(&mut self) -> crate::FieldWriter<'_, BTVERSION_SPEC, 8> {
        <crate::FieldWriter<'_, BTVERSION_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - BR/EDR Core Type (This corresponds to Bluetooth Assigned Numbers document, Core specification versions section)"]
    #[inline(always)]
    pub fn typ(&mut self) -> crate::FieldWriter<'_, BTVERSION_SPEC, 8> {
        <crate::FieldWriter<'_, BTVERSION_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`BTVERSION` register"]
pub struct BTVERSION_SPEC;
unsafe impl crate::RegisterSpec for BTVERSION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
