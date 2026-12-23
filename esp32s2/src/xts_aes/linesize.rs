#[doc = "Register `LINESIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LINESIZE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the data size of a single encryption. 0: 128 bits. 1: 256 bits. 2: 512 bits.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LINESIZE {
    #[doc = "0: 16-byte encryption block size."]
    Bytes16 = 0,
    #[doc = "1: 32-byte encryption block size."]
    Bytes32 = 1,
    #[doc = "2: 64-byte encryption block size."]
    Bytes64 = 2,
}
impl From<LINESIZE> for u8 {
    #[inline(always)]
    fn from(variant: LINESIZE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LINESIZE {
    type Ux = u8;
}
impl crate::IsEnum for LINESIZE {}
impl crate::FieldReader<LINESIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LINESIZE> {
        match self.bits {
            0 => Some(LINESIZE::Bytes16),
            1 => Some(LINESIZE::Bytes32),
            2 => Some(LINESIZE::Bytes64),
            _ => None,
        }
    }
    #[doc = "16-byte encryption block size."]
    #[inline(always)]
    pub fn is_bytes16(&self) -> bool {
        *self == LINESIZE::Bytes16
    }
    #[doc = "32-byte encryption block size."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == LINESIZE::Bytes32
    }
    #[doc = "64-byte encryption block size."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == LINESIZE::Bytes64
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LINESIZE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-byte encryption block size."]
    #[inline(always)]
    pub fn bytes16(self) -> &'a mut REG::W {
        self.variant(LINESIZE::Bytes16)
    }
    #[doc = "32-byte encryption block size."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(LINESIZE::Bytes32)
    }
    #[doc = "64-byte encryption block size."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(LINESIZE::Bytes64)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures the data size of a single encryption. 0: 128 bits. 1: 256 bits. 2: 512 bits."]
    #[inline(always)]
    pub fn linesize(&self) -> crate::FieldReader<LINESIZE> {
        <crate::FieldReader<LINESIZE>>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the data size of a single encryption. 0: 128 bits. 1: 256 bits. 2: 512 bits."]
    #[inline(always)]
    pub fn linesize(&mut self) -> crate::FieldWriter<'_, LINESIZE_SPEC, 2, LINESIZE> {
        <crate::FieldWriter<'_, LINESIZE_SPEC, 2, LINESIZE>>::new(self, 0)
    }
}
#[doc = "`LINESIZE` register"]
pub struct LINESIZE_SPEC;
unsafe impl crate::RegisterSpec for LINESIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
