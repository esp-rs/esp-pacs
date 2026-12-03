#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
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
    #[doc = "Bits 0:15 - Configures operation command type.\\\\ 0x5A5A: Program operation command\\\\ 0x5AA5: Read operation command\\\\ Other values: No effect\\\\"]
    #[inline(always)]
    pub fn op_code(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19 - Configures which block to use for ECDSA key low part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_l_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Configures which block to use for ECDSA key high part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_h_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures operation command type.\\\\ 0x5A5A: Program operation command\\\\ 0x5AA5: Read operation command\\\\ Other values: No effect\\\\"]
    #[inline(always)]
    pub fn op_code(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:19 - Configures which block to use for ECDSA key low part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_l_blk(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23 - Configures which block to use for ECDSA key high part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_h_blk(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 20)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
