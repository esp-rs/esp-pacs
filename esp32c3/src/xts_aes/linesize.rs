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
#[doc = "This bit stores the line size parameter. 0: 16Byte, 1: 32Byte.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LINESIZE {
    #[doc = "0: 16-byte encryption block size."]
    Bytes16 = 0,
    #[doc = "1: 32-byte encryption block size."]
    Bytes32 = 1,
}
impl From<LINESIZE> for bool {
    #[inline(always)]
    fn from(variant: LINESIZE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<LINESIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LINESIZE {
        match self.bits {
            false => LINESIZE::Bytes16,
            true => LINESIZE::Bytes32,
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
}
impl<'a, REG> crate::BitWriter<'a, REG, LINESIZE>
where
    REG: crate::RegisterSpec,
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
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
    #[inline(always)]
    pub fn linesize(&self) -> crate::BitReader<LINESIZE> {
        <crate::BitReader<LINESIZE>>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
    #[inline(always)]
    pub fn linesize(&mut self) -> crate::BitWriter<'_, LINESIZE_SPEC, LINESIZE> {
        <crate::BitWriter<'_, LINESIZE_SPEC, LINESIZE>>::new(self, 0)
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
