#[doc = "Register `CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "DMA access external memory block size. 0: 16 bytes; 1: 32 bytes; 2: 64 bytes; 3:Reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EXT_MEM_BK_SIZE {
    #[doc = "0: DMA access external memory block size is 16 bytes"]
    Size16 = 0,
    #[doc = "1: DMA access external memory block size is 32 bytes"]
    Size32 = 1,
    #[doc = "2: DMA access external memory block size is 64 bytes"]
    Size64 = 2,
}
impl From<EXT_MEM_BK_SIZE> for u8 {
    #[inline(always)]
    fn from(variant: EXT_MEM_BK_SIZE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for EXT_MEM_BK_SIZE {
    type Ux = u8;
}
impl crate::IsEnum for EXT_MEM_BK_SIZE {}
impl crate::FieldReader<EXT_MEM_BK_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<EXT_MEM_BK_SIZE> {
        match self.bits {
            0 => Some(EXT_MEM_BK_SIZE::Size16),
            1 => Some(EXT_MEM_BK_SIZE::Size32),
            2 => Some(EXT_MEM_BK_SIZE::Size64),
            _ => None,
        }
    }
    #[doc = "DMA access external memory block size is 16 bytes"]
    #[inline(always)]
    pub fn is_size_16(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size16
    }
    #[doc = "DMA access external memory block size is 32 bytes"]
    #[inline(always)]
    pub fn is_size_32(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size32
    }
    #[doc = "DMA access external memory block size is 64 bytes"]
    #[inline(always)]
    pub fn is_size_64(&self) -> bool {
        *self == EXT_MEM_BK_SIZE::Size64
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, EXT_MEM_BK_SIZE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DMA access external memory block size is 16 bytes"]
    #[inline(always)]
    pub fn size_16(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size16)
    }
    #[doc = "DMA access external memory block size is 32 bytes"]
    #[inline(always)]
    pub fn size_32(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size32)
    }
    #[doc = "DMA access external memory block size is 64 bytes"]
    #[inline(always)]
    pub fn size_64(self) -> &'a mut REG::W {
        self.variant(EXT_MEM_BK_SIZE::Size64)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:11 - This register is used to generate the CRYPTO_DMA_INFIFO_FULL_WM_INT interrupt when the byte number is up to the value of the register."]
    #[inline(always)]
    pub fn infifo_full_thrs(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn check_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - DMA access external memory block size. 0: 16 bytes; 1: 32 bytes; 2: 64 bytes; 3:Reserved."]
    #[inline(always)]
    pub fn ext_mem_bk_size(&self) -> crate::FieldReader<EXT_MEM_BK_SIZE> {
        <crate::FieldReader<EXT_MEM_BK_SIZE>>::new(((self.bits >> 13) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - This register is used to generate the CRYPTO_DMA_INFIFO_FULL_WM_INT interrupt when the byte number is up to the value of the register."]
    #[inline(always)]
    pub fn infifo_full_thrs(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CONF1_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bit 12 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn check_owner(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:14 - DMA access external memory block size. 0: 16 bytes; 1: 32 bytes; 2: 64 bytes; 3:Reserved."]
    #[inline(always)]
    pub fn ext_mem_bk_size(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 2, EXT_MEM_BK_SIZE> {
        <crate::FieldWriter<'_, CONF1_SPEC, 2, EXT_MEM_BK_SIZE>>::new(self, 13)
    }
}
#[doc = "`CONF1` register"]
pub struct CONF1_SPEC;
unsafe impl crate::RegisterSpec for CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
