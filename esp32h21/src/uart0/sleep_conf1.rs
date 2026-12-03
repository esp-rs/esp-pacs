#[doc = "Register `SLEEP_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLEEP_CONF1` writer"]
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
    #[doc = "Bits 0:7 - This register restores the specified char0 to wake up"]
    #[inline(always)]
    pub fn wk_char0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - This register restores the specified char0 to wake up"]
    #[inline(always)]
    pub fn wk_char0(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF1_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`SLEEP_CONF1` register"]
pub struct SLEEP_CONF1_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
