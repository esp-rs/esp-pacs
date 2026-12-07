#[doc = "Register `CHNL1_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL1_CFG0` writer"]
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
    #[doc = "Bit 0 - Set this bit to bypass stage 1 re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg1_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass stage 0 re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg0_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to bypass fractional re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_frac_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write this bit to configure stage 1 re-sampler mode in channel1, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl1_rs2_stg1_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write this bit to configure stage 0 re-sampler mode in channel1, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl1_rs2_stg0_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to move fraction re-sampler to the first stage in channel1, it should be 1 when input frequency is higher the output."]
    #[inline(always)]
    pub fn chnl1_frac_ahead(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to disable shift phase when 2 interpolation by factor of 2 in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_selphase0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - Write the bit to configure the channel mode,0: in and out are both mono, 1: in and out is both dual, 2: in is mono, out is dual, 3, in is dual, out is mono."]
    #[inline(always)]
    pub fn chnl1_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - Write the bit to configure which 16bits data will be processing."]
    #[inline(always)]
    pub fn chnl1_sel(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to bypass stage 1 re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg1_bypass(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass stage 0 re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg0_bypass(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to bypass fractional re-sampler in channel1."]
    #[inline(always)]
    pub fn chnl1_frac_bypass(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write this bit to configure stage 1 re-sampler mode in channel1, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl1_rs2_stg1_mode(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write this bit to configure stage 0 re-sampler mode in channel1, 0: interpolation by factor of 2, 1: decimation by factor of 2."]
    #[inline(always)]
    pub fn chnl1_rs2_stg0_mode(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to move fraction re-sampler to the first stage in channel1, it should be 1 when input frequency is higher the output."]
    #[inline(always)]
    pub fn chnl1_frac_ahead(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to disable shift phase when 2 interpolation by factor of 2 in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_selphase0(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:8 - Write the bit to configure the channel mode,0: in and out are both mono, 1: in and out is both dual, 2: in is mono, out is dual, 3, in is dual, out is mono."]
    #[inline(always)]
    pub fn chnl1_mode(&mut self) -> crate::FieldWriter<'_, CHNL1_CFG0_SPEC, 2> {
        <crate::FieldWriter<'_, CHNL1_CFG0_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bit 9 - Write the bit to configure which 16bits data will be processing."]
    #[inline(always)]
    pub fn chnl1_sel(&mut self) -> crate::BitWriter<'_, CHNL1_CFG0_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG0_SPEC>>::new(self, 9)
    }
}
#[doc = "`CHNL1_CFG0` register"]
pub struct CHNL1_CFG0_SPEC;
unsafe impl crate::RegisterSpec for CHNL1_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
