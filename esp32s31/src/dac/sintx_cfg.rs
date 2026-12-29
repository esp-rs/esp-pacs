#[doc = "Register `SINTX_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SINTX_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "right shift scaling config for LUT output of sintx for pad 0\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCALE {
    #[doc = "0: 0 dB attenuation (full scale)."]
    Db0  = 0,
    #[doc = "1: -6 dB attenuation (1/2 scale)."]
    Db6  = 1,
    #[doc = "2: -12 dB attenuation (1/4 scale)."]
    Db12 = 2,
    #[doc = "3: -18 dB attenuation (1/8 scale)."]
    Db18 = 3,
}
impl From<SCALE> for u8 {
    #[inline(always)]
    fn from(variant: SCALE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCALE {
    type Ux = u8;
}
impl crate::IsEnum for SCALE {}
impl crate::FieldReader<SCALE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SCALE {
        match self.bits {
            0 => SCALE::Db0,
            1 => SCALE::Db6,
            2 => SCALE::Db12,
            3 => SCALE::Db18,
            _ => unreachable!(),
        }
    }
    #[doc = "0 dB attenuation (full scale)."]
    #[inline(always)]
    pub fn is_db0(&self) -> bool {
        *self == SCALE::Db0
    }
    #[doc = "-6 dB attenuation (1/2 scale)."]
    #[inline(always)]
    pub fn is_db6(&self) -> bool {
        *self == SCALE::Db6
    }
    #[doc = "-12 dB attenuation (1/4 scale)."]
    #[inline(always)]
    pub fn is_db12(&self) -> bool {
        *self == SCALE::Db12
    }
    #[doc = "-18 dB attenuation (1/8 scale)."]
    #[inline(always)]
    pub fn is_db18(&self) -> bool {
        *self == SCALE::Db18
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SCALE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0 dB attenuation (full scale)."]
    #[inline(always)]
    pub fn db0(self) -> &'a mut REG::W {
        self.variant(SCALE::Db0)
    }
    #[doc = "-6 dB attenuation (1/2 scale)."]
    #[inline(always)]
    pub fn db6(self) -> &'a mut REG::W {
        self.variant(SCALE::Db6)
    }
    #[doc = "-12 dB attenuation (1/4 scale)."]
    #[inline(always)]
    pub fn db12(self) -> &'a mut REG::W {
        self.variant(SCALE::Db12)
    }
    #[doc = "-18 dB attenuation (1/8 scale)."]
    #[inline(always)]
    pub fn db18(self) -> &'a mut REG::W {
        self.variant(SCALE::Db18)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - 1:enable software adjusting current sintx output data 0:disable software adjustment"]
    #[inline(always)]
    pub fn sw_tone(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - software adjust angle velocity foot step for sintx LUT input"]
    #[inline(always)]
    pub fn sw_fstep(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
    #[doc = "Bits 17:18 - right shift scaling config for LUT output of sintx for pad 0"]
    #[inline(always)]
    pub fn scale_1(&self) -> crate::FieldReader<SCALE> {
        <crate::FieldReader<SCALE>>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:20 - software adjust angle velocity foot step for sintx LUT input"]
    #[inline(always)]
    pub fn scale_2(&self) -> crate::FieldReader<SCALE> {
        <crate::FieldReader<SCALE>>::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bits 21:22 - bit 1: invert the highest bit of output for pad 0 Bit 0: invert the entire output for pad 0"]
    #[inline(always)]
    pub fn inv_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - bit 1: invert the highest bit of output for pad 1 Bit 0: invert the entire output for pad 1"]
    #[inline(always)]
    pub fn inv_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:enable software adjusting current sintx output data 0:disable software adjustment"]
    #[inline(always)]
    pub fn sw_tone(&mut self) -> crate::BitWriter<'_, SINTX_CFG_SPEC> {
        <crate::BitWriter<'_, SINTX_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:16 - software adjust angle velocity foot step for sintx LUT input"]
    #[inline(always)]
    pub fn sw_fstep(&mut self) -> crate::FieldWriter<'_, SINTX_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SINTX_CFG_SPEC, 16, u16>>::new(self, 1)
    }
    #[doc = "Bits 17:18 - right shift scaling config for LUT output of sintx for pad 0"]
    #[inline(always)]
    pub fn scale_1(&mut self) -> crate::FieldWriter<'_, SINTX_CFG_SPEC, 2, SCALE, crate::Safe> {
        <crate::FieldWriter<'_, SINTX_CFG_SPEC, 2, SCALE, crate::Safe>>::new(self, 17)
    }
    #[doc = "Bits 19:20 - software adjust angle velocity foot step for sintx LUT input"]
    #[inline(always)]
    pub fn scale_2(&mut self) -> crate::FieldWriter<'_, SINTX_CFG_SPEC, 2, SCALE, crate::Safe> {
        <crate::FieldWriter<'_, SINTX_CFG_SPEC, 2, SCALE, crate::Safe>>::new(self, 19)
    }
    #[doc = "Bits 21:22 - bit 1: invert the highest bit of output for pad 0 Bit 0: invert the entire output for pad 0"]
    #[inline(always)]
    pub fn inv_1(&mut self) -> crate::FieldWriter<'_, SINTX_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, SINTX_CFG_SPEC, 2>>::new(self, 21)
    }
    #[doc = "Bits 23:24 - bit 1: invert the highest bit of output for pad 1 Bit 0: invert the entire output for pad 1"]
    #[inline(always)]
    pub fn inv_2(&mut self) -> crate::FieldWriter<'_, SINTX_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, SINTX_CFG_SPEC, 2>>::new(self, 23)
    }
}
#[doc = "`SINTX_CFG` register"]
pub struct SINTX_CFG_SPEC;
unsafe impl crate::RegisterSpec for SINTX_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
