#[doc = "Register `AES_SHA_SELECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AES_SHA_SELECT` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select one between AES and SHA to use DMA. 0: AES. 1: SHA.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SELECT {
    #[doc = "0: The AES peripheral uses the Crypto DMA"]
    Aes = 0,
    #[doc = "1: The SHA peripheral uses the Crypto DMA"]
    Sha = 1,
}
impl From<SELECT> for bool {
    #[inline(always)]
    fn from(variant: SELECT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SELECT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SELECT {
        match self.bits {
            false => SELECT::Aes,
            true => SELECT::Sha,
        }
    }
    #[doc = "The AES peripheral uses the Crypto DMA"]
    #[inline(always)]
    pub fn is_aes(&self) -> bool {
        *self == SELECT::Aes
    }
    #[doc = "The SHA peripheral uses the Crypto DMA"]
    #[inline(always)]
    pub fn is_sha(&self) -> bool {
        *self == SELECT::Sha
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SELECT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "The AES peripheral uses the Crypto DMA"]
    #[inline(always)]
    pub fn aes(self) -> &'a mut REG::W {
        self.variant(SELECT::Aes)
    }
    #[doc = "The SHA peripheral uses the Crypto DMA"]
    #[inline(always)]
    pub fn sha(self) -> &'a mut REG::W {
        self.variant(SELECT::Sha)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Select one between AES and SHA to use DMA. 0: AES. 1: SHA."]
    #[inline(always)]
    pub fn select(&self) -> crate::BitReader<SELECT> {
        <crate::BitReader<SELECT>>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Select one between AES and SHA to use DMA. 0: AES. 1: SHA."]
    #[inline(always)]
    pub fn select(&mut self) -> crate::BitWriter<'_, AES_SHA_SELECT_SPEC, SELECT> {
        <crate::BitWriter<'_, AES_SHA_SELECT_SPEC, SELECT>>::new(self, 0)
    }
}
#[doc = "`AES_SHA_SELECT` register"]
pub struct AES_SHA_SELECT_SPEC;
unsafe impl crate::RegisterSpec for AES_SHA_SELECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
