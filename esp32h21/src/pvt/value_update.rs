#[doc = "Register `VALUE_UPDATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VALUE_UPDATE` writer"]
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
    #[doc = "Bit 1 - needs field desc"]
    #[inline(always)]
    pub fn bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn value_update(&mut self) -> crate::BitWriter<'_, VALUE_UPDATE_SPEC> {
        <crate::BitWriter<'_, VALUE_UPDATE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - needs field desc"]
    #[inline(always)]
    pub fn bypass(&mut self) -> crate::BitWriter<'_, VALUE_UPDATE_SPEC> {
        <crate::BitWriter<'_, VALUE_UPDATE_SPEC>>::new(self, 1)
    }
}
#[doc = "`VALUE_UPDATE` register"]
pub struct VALUE_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for VALUE_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
