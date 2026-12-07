#[doc = "Register `ESC_CONF%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ESC_CONF%s` writer"]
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
    #[doc = "Bits 0:7 - This register is used to define the separate char that need to be encoded, default is 0xc0."]
    #[inline(always)]
    pub fn seper_char(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - This register is used to define the first char of slip escape sequence when encoding the separate char, default is 0xdb."]
    #[inline(always)]
    pub fn seper_esc_char0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - This register is used to define the second char of slip escape sequence when encoding the separate char, default is 0xdc."]
    #[inline(always)]
    pub fn seper_esc_char1(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - This register is used to define the separate char that need to be encoded, default is 0xc0."]
    #[inline(always)]
    pub fn seper_char(&mut self) -> crate::FieldWriter<'_, ESC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - This register is used to define the first char of slip escape sequence when encoding the separate char, default is 0xdb."]
    #[inline(always)]
    pub fn seper_esc_char0(&mut self) -> crate::FieldWriter<'_, ESC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - This register is used to define the second char of slip escape sequence when encoding the separate char, default is 0xdc."]
    #[inline(always)]
    pub fn seper_esc_char1(&mut self) -> crate::FieldWriter<'_, ESC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, ESC_CONF_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`ESC_CONF%s` register"]
pub struct ESC_CONF_SPEC;
unsafe impl crate::RegisterSpec for ESC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00dc_dbc0;
}
