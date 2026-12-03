#[doc = "Register `WORLD_PREPARE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WORLD_PREPARE` writer"]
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
    #[doc = "Bits 0:1 - This field to used to set world to enter, 2'b01 means WORLD0, 2'b10 means WORLD1"]
    #[inline(always)]
    pub fn world_prepare(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - This field to used to set world to enter, 2'b01 means WORLD0, 2'b10 means WORLD1"]
    #[inline(always)]
    pub fn world_prepare(&mut self) -> crate::FieldWriter<'_, WORLD_PREPARE_SPEC, 2> {
        <crate::FieldWriter<'_, WORLD_PREPARE_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`WORLD_PREPARE` register"]
pub struct WORLD_PREPARE_SPEC;
unsafe impl crate::RegisterSpec for WORLD_PREPARE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
