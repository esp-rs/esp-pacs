#[doc = "Register `SLEEP_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLEEP_CONF0` writer"]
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
    #[doc = "Bits 0:7 - This register restores the specified wake up char1 to wake up"]
    #[inline(always)]
    pub fn wk_char1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - This register restores the specified wake up char2 to wake up"]
    #[inline(always)]
    pub fn wk_char2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - This register restores the specified wake up char3 to wake up"]
    #[inline(always)]
    pub fn wk_char3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - This register restores the specified wake up char4 to wake up"]
    #[inline(always)]
    pub fn wk_char4(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - This register restores the specified wake up char1 to wake up"]
    #[inline(always)]
    pub fn wk_char1(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - This register restores the specified wake up char2 to wake up"]
    #[inline(always)]
    pub fn wk_char2(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - This register restores the specified wake up char3 to wake up"]
    #[inline(always)]
    pub fn wk_char3(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - This register restores the specified wake up char4 to wake up"]
    #[inline(always)]
    pub fn wk_char4(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`SLEEP_CONF0` register"]
pub struct SLEEP_CONF0_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
