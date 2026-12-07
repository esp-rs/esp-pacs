#[doc = "Register `ESC_CONF3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ESC_CONF3` writer"]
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
    #[doc = "Bits 0:7 - Configures the character that needs to be decoded. The default value is 0x13 used as a flow control character."]
    #[inline(always)]
    pub fn esc_seq2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the first character of SLIP escape sequence. The default value is 0xDB."]
    #[inline(always)]
    pub fn esc_seq2_char0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configures the second character of SLIP escape sequence. The default value is 0xDF."]
    #[inline(always)]
    pub fn esc_seq2_char1(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - Configures the character that needs to be decoded. The default value is 0x13 used as a flow control character."]
    #[inline(always)]
    pub fn esc_seq2(&mut self) -> crate::FieldWriter<'_, ESC_CONF3_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF3_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the first character of SLIP escape sequence. The default value is 0xDB."]
    #[inline(always)]
    pub fn esc_seq2_char0(&mut self) -> crate::FieldWriter<'_, ESC_CONF3_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF3_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the second character of SLIP escape sequence. The default value is 0xDF."]
    #[inline(always)]
    pub fn esc_seq2_char1(&mut self) -> crate::FieldWriter<'_, ESC_CONF3_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF3_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`ESC_CONF3` register"]
pub struct ESC_CONF3_SPEC;
unsafe impl crate::RegisterSpec for ESC_CONF3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00df_db13;
}
