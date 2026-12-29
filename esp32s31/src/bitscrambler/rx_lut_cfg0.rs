#[doc = "Register `RX_LUT_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_LUT_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "write this bits to specify the bytes mode of LUT RAM, 0: 1 byte,1: 2bytes, 2: 4 bytes\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LUT_MODE {
    #[doc = "0: 1-byte LUT width (8-bit entries)."]
    Bytes1 = 0,
    #[doc = "1: 2-byte LUT width (16-bit entries)."]
    Bytes2 = 1,
    #[doc = "2: 4-byte LUT width (32-bit entries)."]
    Bytes4 = 2,
}
impl From<LUT_MODE> for u8 {
    #[inline(always)]
    fn from(variant: LUT_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LUT_MODE {
    type Ux = u8;
}
impl crate::IsEnum for LUT_MODE {}
impl crate::FieldReader<LUT_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LUT_MODE> {
        match self.bits {
            0 => Some(LUT_MODE::Bytes1),
            1 => Some(LUT_MODE::Bytes2),
            2 => Some(LUT_MODE::Bytes4),
            _ => None,
        }
    }
    #[doc = "1-byte LUT width (8-bit entries)."]
    #[inline(always)]
    pub fn is_bytes1(&self) -> bool {
        *self == LUT_MODE::Bytes1
    }
    #[doc = "2-byte LUT width (16-bit entries)."]
    #[inline(always)]
    pub fn is_bytes2(&self) -> bool {
        *self == LUT_MODE::Bytes2
    }
    #[doc = "4-byte LUT width (32-bit entries)."]
    #[inline(always)]
    pub fn is_bytes4(&self) -> bool {
        *self == LUT_MODE::Bytes4
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LUT_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1-byte LUT width (8-bit entries)."]
    #[inline(always)]
    pub fn bytes1(self) -> &'a mut REG::W {
        self.variant(LUT_MODE::Bytes1)
    }
    #[doc = "2-byte LUT width (16-bit entries)."]
    #[inline(always)]
    pub fn bytes2(self) -> &'a mut REG::W {
        self.variant(LUT_MODE::Bytes2)
    }
    #[doc = "4-byte LUT width (32-bit entries)."]
    #[inline(always)]
    pub fn bytes4(self) -> &'a mut REG::W {
        self.variant(LUT_MODE::Bytes4)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:10 - write this bits to specify the bytes position of LUT RAM based on reg_bitscrambler_rx_lut_mode"]
    #[inline(always)]
    pub fn rx_lut_idx(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:12 - write this bits to specify the bytes mode of LUT RAM, 0: 1 byte,1: 2bytes, 2: 4 bytes"]
    #[inline(always)]
    pub fn rx_lut_mode(&self) -> crate::FieldReader<LUT_MODE> {
        <crate::FieldReader<LUT_MODE>>::new(((self.bits >> 11) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - write this bits to specify the bytes position of LUT RAM based on reg_bitscrambler_rx_lut_mode"]
    #[inline(always)]
    pub fn rx_lut_idx(&mut self) -> crate::FieldWriter<'_, RX_LUT_CFG0_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RX_LUT_CFG0_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:12 - write this bits to specify the bytes mode of LUT RAM, 0: 1 byte,1: 2bytes, 2: 4 bytes"]
    #[inline(always)]
    pub fn rx_lut_mode(&mut self) -> crate::FieldWriter<'_, RX_LUT_CFG0_SPEC, 2, LUT_MODE> {
        <crate::FieldWriter<'_, RX_LUT_CFG0_SPEC, 2, LUT_MODE>>::new(self, 11)
    }
}
#[doc = "`RX_LUT_CFG0` register"]
pub struct RX_LUT_CFG0_SPEC;
unsafe impl crate::RegisterSpec for RX_LUT_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
