#[doc = "Register `XTS_AES_KEY_UPDATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTS_AES_KEY_UPDATE` writer"]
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
    #[doc = "Bit 0 - Set this bit to update xts_aes key"]
    #[inline(always)]
    pub fn xts_aes_key_update(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to update xts_aes key"]
    #[inline(always)]
    pub fn xts_aes_key_update(&mut self) -> crate::BitWriter<'_, XTS_AES_KEY_UPDATE_SPEC> {
        <crate::BitWriter<'_, XTS_AES_KEY_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`XTS_AES_KEY_UPDATE` register"]
pub struct XTS_AES_KEY_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for XTS_AES_KEY_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
