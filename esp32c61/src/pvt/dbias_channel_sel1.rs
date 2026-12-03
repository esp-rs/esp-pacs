#[doc = "Register `DBIAS_CHANNEL_SEL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBIAS_CHANNEL_SEL1` writer"]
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
    #[doc = "Bits 25:31 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel4_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 25:31 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel4_sel(&mut self) -> crate::FieldWriter<'_, DBIAS_CHANNEL_SEL1_SPEC, 7> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL_SEL1_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`DBIAS_CHANNEL_SEL1` register"]
pub struct DBIAS_CHANNEL_SEL1_SPEC;
unsafe impl crate::RegisterSpec for DBIAS_CHANNEL_SEL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_0000;
}
