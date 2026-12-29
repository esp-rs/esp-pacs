#[doc = "Register `CHNL0_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL0_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Write this bit to configure stage 1 re-sampler mode in channel0, 0: interpolation by factor of 2, 1: decimation by factor of 2.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RESAMPLER_MODE {
    #[doc = "0: Interpolation by a factor of 2."]
    Interpolate = 0,
    #[doc = "1: Decimation by a factor of 2."]
    Decimate    = 1,
}
impl From<RESAMPLER_MODE> for bool {
    #[inline(always)]
    fn from(variant: RESAMPLER_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RESAMPLER_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RESAMPLER_MODE {
        match self.bits {
            false => RESAMPLER_MODE::Interpolate,
            true => RESAMPLER_MODE::Decimate,
        }
    }
    #[doc = "Interpolation by a factor of 2."]
    #[inline(always)]
    pub fn is_interpolate(&self) -> bool {
        *self == RESAMPLER_MODE::Interpolate
    }
    #[doc = "Decimation by a factor of 2."]
    #[inline(always)]
    pub fn is_decimate(&self) -> bool {
        *self == RESAMPLER_MODE::Decimate
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RESAMPLER_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Interpolation by a factor of 2."]
    #[inline(always)]
    pub fn interpolate(self) -> &'a mut REG::W {
        self.variant(RESAMPLER_MODE::Interpolate)
    }
    #[doc = "Decimation by a factor of 2."]
    #[inline(always)]
    pub fn decimate(self) -> &'a mut REG::W {
        self.variant(RESAMPLER_MODE::Decimate)
    }
}
#[doc = "Write the bit to configure the channel mode,0: in and out are both mono, 1: in and out is both dual, 2: in is mono, out is dual, 3, in is dual, out is mono.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CHANNEL_MODE {
    #[doc = "0: Input and output are both mono."]
    MonoToMono = 0,
    #[doc = "1: Input and output are both stereo (dual channel)."]
    DualToDual = 1,
    #[doc = "2: Input is mono, output is stereo (dual channel)."]
    MonoToDual = 2,
    #[doc = "3: Input is stereo (dual channel), output is mono."]
    DualToMono = 3,
}
impl From<CHANNEL_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CHANNEL_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CHANNEL_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CHANNEL_MODE {}
impl crate::FieldReader<CHANNEL_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CHANNEL_MODE {
        match self.bits {
            0 => CHANNEL_MODE::MonoToMono,
            1 => CHANNEL_MODE::DualToDual,
            2 => CHANNEL_MODE::MonoToDual,
            3 => CHANNEL_MODE::DualToMono,
            _ => unreachable!(),
        }
    }
    #[doc = "Input and output are both mono."]
    #[inline(always)]
    pub fn is_mono_to_mono(&self) -> bool {
        *self == CHANNEL_MODE::MonoToMono
    }
    #[doc = "Input and output are both stereo (dual channel)."]
    #[inline(always)]
    pub fn is_dual_to_dual(&self) -> bool {
        *self == CHANNEL_MODE::DualToDual
    }
    #[doc = "Input is mono, output is stereo (dual channel)."]
    #[inline(always)]
    pub fn is_mono_to_dual(&self) -> bool {
        *self == CHANNEL_MODE::MonoToDual
    }
    #[doc = "Input is stereo (dual channel), output is mono."]
    #[inline(always)]
    pub fn is_dual_to_mono(&self) -> bool {
        *self == CHANNEL_MODE::DualToMono
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CHANNEL_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Input and output are both mono."]
    #[inline(always)]
    pub fn mono_to_mono(self) -> &'a mut REG::W {
        self.variant(CHANNEL_MODE::MonoToMono)
    }
    #[doc = "Input and output are both stereo (dual channel)."]
    #[inline(always)]
    pub fn dual_to_dual(self) -> &'a mut REG::W {
        self.variant(CHANNEL_MODE::DualToDual)
    }
    #[doc = "Input is mono, output is stereo (dual channel)."]
    #[inline(always)]
    pub fn mono_to_dual(self) -> &'a mut REG::W {
        self.variant(CHANNEL_MODE::MonoToDual)
    }
    #[doc = "Input is stereo (dual channel), output is mono."]
    #[inline(always)]
    pub fn dual_to_mono(self) -> &'a mut REG::W {
        self.variant(CHANNEL_MODE::DualToMono)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to bypass stage 1 re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_stg1_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass stage 0 re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_stg0_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to bypass fractional re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_frac_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write this bit to configure stage 1 re-sampler mode in channel0, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl0_rs2_stg1_mode(&self) -> crate::BitReader<RESAMPLER_MODE> {
        <crate::BitReader<RESAMPLER_MODE>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write this bit to configure stage 0 re-sampler mode in channel0, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl0_rs2_stg0_mode(&self) -> crate::BitReader<RESAMPLER_MODE> {
        <crate::BitReader<RESAMPLER_MODE>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to move fraction re-sampler to the first stage in channel0, it should be 1 when input frequency is higher the output."]
    #[inline(always)]
    pub fn chnl0_frac_ahead(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to disable shift phase when 2 interpolation by factor of 2 in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_selphase0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - Write the bit to configure the channel mode,0: in and out are both mono, 1: in and out is both dual, 2: in is mono, out is dual, 3, in is dual, out is mono."]
    #[inline(always)]
    pub fn chnl0_mode(&self) -> crate::FieldReader<CHANNEL_MODE> {
        <crate::FieldReader<CHANNEL_MODE>>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - Write the bit to configure which 16bits data will be processing."]
    #[inline(always)]
    pub fn chnl0_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to bypass stage 1 re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_stg1_bypass(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass stage 0 re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_stg0_bypass(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to bypass fractional re-sampler in channel0."]
    #[inline(always)]
    pub fn chnl0_frac_bypass(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write this bit to configure stage 1 re-sampler mode in channel0, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl0_rs2_stg1_mode(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC, RESAMPLER_MODE> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC, RESAMPLER_MODE>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write this bit to configure stage 0 re-sampler mode in channel0, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl0_rs2_stg0_mode(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC, RESAMPLER_MODE> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC, RESAMPLER_MODE>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to move fraction re-sampler to the first stage in channel0, it should be 1 when input frequency is higher the output."]
    #[inline(always)]
    pub fn chnl0_frac_ahead(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to disable shift phase when 2 interpolation by factor of 2 in channel0."]
    #[inline(always)]
    pub fn chnl0_rs2_selphase0(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:8 - Write the bit to configure the channel mode,0: in and out are both mono, 1: in and out is both dual, 2: in is mono, out is dual, 3, in is dual, out is mono."]
    #[inline(always)]
    pub fn chnl0_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, CHNL0_CFG0_SPEC, 2, CHANNEL_MODE, crate::Safe> {
        <crate::FieldWriter<'_, CHNL0_CFG0_SPEC, 2, CHANNEL_MODE, crate::Safe>>::new(self, 7)
    }
    #[doc = "Bit 9 - Write the bit to configure which 16bits data will be processing."]
    #[inline(always)]
    pub fn chnl0_sel(&mut self) -> crate::BitWriter<'_, CHNL0_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG0_SPEC>>::new(self, 9)
    }
}
#[doc = "`CHNL0_CFG0` register"]
pub struct CHNL0_CFG0_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
