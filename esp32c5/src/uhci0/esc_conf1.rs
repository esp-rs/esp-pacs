#[doc = "Register `ESC_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ESC_CONF1` writer"]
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
    #[doc = "Bits 0:7 - Configures the character that needs to be encoded. The default value is 0xDB used as the first character of SLIP escape sequence."]
    #[inline(always)]
    pub fn esc_seq0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the first character of SLIP escape sequence. The default value is 0xDB."]
    #[inline(always)]
    pub fn esc_seq0_char0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configures the second character of SLIP escape sequence. The default value is 0xDD."]
    #[inline(always)]
    pub fn esc_seq0_char1(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - Configures the character that needs to be encoded. The default value is 0xDB used as the first character of SLIP escape sequence."]
    #[inline(always)]
    pub fn esc_seq0(&mut self) -> crate::FieldWriter<'_, ESC_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the first character of SLIP escape sequence. The default value is 0xDB."]
    #[inline(always)]
    pub fn esc_seq0_char0(&mut self) -> crate::FieldWriter<'_, ESC_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the second character of SLIP escape sequence. The default value is 0xDD."]
    #[inline(always)]
    pub fn esc_seq0_char1(&mut self) -> crate::FieldWriter<'_, ESC_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF1_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`ESC_CONF1` register"]
pub struct ESC_CONF1_SPEC;
unsafe impl crate::RegisterSpec for ESC_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00dd_dbdb;
}
