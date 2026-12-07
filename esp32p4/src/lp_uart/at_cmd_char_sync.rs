#[doc = "Register `AT_CMD_CHAR_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AT_CMD_CHAR_SYNC` writer"]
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
    #[doc = "Bits 0:7 - This register is used to configure the content of at_cmd char."]
    #[inline(always)]
    pub fn at_cmd_char(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - This register is used to configure the num of continuous at_cmd chars received by receiver."]
    #[inline(always)]
    pub fn char_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - This register is used to configure the content of at_cmd char."]
    #[inline(always)]
    pub fn at_cmd_char(&mut self) -> crate::FieldWriter<'_, AT_CMD_CHAR_SYNC_SPEC, 8> {
        <crate::FieldWriter<'_, AT_CMD_CHAR_SYNC_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - This register is used to configure the num of continuous at_cmd chars received by receiver."]
    #[inline(always)]
    pub fn char_num(&mut self) -> crate::FieldWriter<'_, AT_CMD_CHAR_SYNC_SPEC, 8> {
        <crate::FieldWriter<'_, AT_CMD_CHAR_SYNC_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`AT_CMD_CHAR_SYNC` register"]
pub struct AT_CMD_CHAR_SYNC_SPEC;
unsafe impl crate::RegisterSpec for AT_CMD_CHAR_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x032b;
}
