#[doc = "Register `MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE` writer"]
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
    #[doc = "Bits 0:2 - Configures the key length and encryption / decryption of the AES accelerator.\\\\ 0: AES-128 encryption\\\\ 1: AES-192 encryption\\\\ 2: AES-256 encryption\\\\ 3: Reserved\\\\ 4: AES-128 decryption\\\\ 5: AES-192 decryption\\\\ 6: AES-256 decryption\\\\ 7: Reserved\\\\"]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 4 - Configures the AES accelerator use software key or hardware key.\\\\ 0: Software key. \\\\ 1: Hardware key. \\\\"]
    #[inline(always)]
    pub fn use_hardware_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the key length and encryption / decryption of the AES accelerator.\\\\ 0: AES-128 encryption\\\\ 1: AES-192 encryption\\\\ 2: AES-256 encryption\\\\ 3: Reserved\\\\ 4: AES-128 decryption\\\\ 5: AES-192 decryption\\\\ 6: AES-256 decryption\\\\ 7: Reserved\\\\"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, MODE_SPEC, 3> {
        <crate::FieldWriter<'_, MODE_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 4 - Configures the AES accelerator use software key or hardware key.\\\\ 0: Software key. \\\\ 1: Hardware key. \\\\"]
    #[inline(always)]
    pub fn use_hardware_key(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 4)
    }
}
#[doc = "`MODE` register"]
pub struct MODE_SPEC;
unsafe impl crate::RegisterSpec for MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
