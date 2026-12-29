#[doc = "Register `CHNL1_CFG6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL1_CFG6` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Write the bits to specify the which eof will be written to DMA. 0: counter eof, 1: DMA ineof, 2: both counter eof and DMA ineof, 3 none.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_EOF_GEN_MODE {
    #[doc = "0: Generate EOF from the output sample counter."]
    CounterEof = 0,
    #[doc = "1: Generate EOF from the DMA input EOF signal."]
    DmaInEof   = 1,
    #[doc = "2: Generate EOF from both the output sample counter and DMA input EOF."]
    Both       = 2,
    #[doc = "3: Do not generate EOF."]
    None       = 3,
}
impl From<OUT_EOF_GEN_MODE> for u8 {
    #[inline(always)]
    fn from(variant: OUT_EOF_GEN_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_EOF_GEN_MODE {
    type Ux = u8;
}
impl crate::IsEnum for OUT_EOF_GEN_MODE {}
impl crate::FieldReader<OUT_EOF_GEN_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_EOF_GEN_MODE {
        match self.bits {
            0 => OUT_EOF_GEN_MODE::CounterEof,
            1 => OUT_EOF_GEN_MODE::DmaInEof,
            2 => OUT_EOF_GEN_MODE::Both,
            3 => OUT_EOF_GEN_MODE::None,
            _ => unreachable!(),
        }
    }
    #[doc = "Generate EOF from the output sample counter."]
    #[inline(always)]
    pub fn is_counter_eof(&self) -> bool {
        *self == OUT_EOF_GEN_MODE::CounterEof
    }
    #[doc = "Generate EOF from the DMA input EOF signal."]
    #[inline(always)]
    pub fn is_dma_in_eof(&self) -> bool {
        *self == OUT_EOF_GEN_MODE::DmaInEof
    }
    #[doc = "Generate EOF from both the output sample counter and DMA input EOF."]
    #[inline(always)]
    pub fn is_both(&self) -> bool {
        *self == OUT_EOF_GEN_MODE::Both
    }
    #[doc = "Do not generate EOF."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == OUT_EOF_GEN_MODE::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, OUT_EOF_GEN_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Generate EOF from the output sample counter."]
    #[inline(always)]
    pub fn counter_eof(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_GEN_MODE::CounterEof)
    }
    #[doc = "Generate EOF from the DMA input EOF signal."]
    #[inline(always)]
    pub fn dma_in_eof(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_GEN_MODE::DmaInEof)
    }
    #[doc = "Generate EOF from both the output sample counter and DMA input EOF."]
    #[inline(always)]
    pub fn both(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_GEN_MODE::Both)
    }
    #[doc = "Do not generate EOF."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_GEN_MODE::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Write the bits to specify the which eof will be written to DMA. 0: counter eof, 1: DMA ineof, 2: both counter eof and DMA ineof, 3 none."]
    #[inline(always)]
    pub fn chnl1_out_eof_gen_mode(&self) -> crate::FieldReader<OUT_EOF_GEN_MODE> {
        <crate::FieldReader<OUT_EOF_GEN_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to enable out data byte counter."]
    #[inline(always)]
    pub fn chnl1_out_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable out data byte counter compensation when using fractional re-sampler and decimation by factor of 2 which results in reg_chnl1_out_cnt >= reg_chnl1_out_len"]
    #[inline(always)]
    pub fn chnl1_out_samples_comp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:31 - Write the bits to specify the data byte number of data to the DMA, the counter eof will be set when the counter approaches."]
    #[inline(always)]
    pub fn chnl1_out_len(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Write the bits to specify the which eof will be written to DMA. 0: counter eof, 1: DMA ineof, 2: both counter eof and DMA ineof, 3 none."]
    #[inline(always)]
    pub fn chnl1_out_eof_gen_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, CHNL1_CFG6_SPEC, 2, OUT_EOF_GEN_MODE, crate::Safe> {
        <crate::FieldWriter<'_, CHNL1_CFG6_SPEC, 2, OUT_EOF_GEN_MODE, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to enable out data byte counter."]
    #[inline(always)]
    pub fn chnl1_out_cnt_ena(&mut self) -> crate::BitWriter<'_, CHNL1_CFG6_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG6_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to clear out data byte counter."]
    #[inline(always)]
    pub fn chnl1_out_cnt_clr(&mut self) -> crate::BitWriter<'_, CHNL1_CFG6_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG6_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable out data byte counter compensation when using fractional re-sampler and decimation by factor of 2 which results in reg_chnl1_out_cnt >= reg_chnl1_out_len"]
    #[inline(always)]
    pub fn chnl1_out_samples_comp(&mut self) -> crate::BitWriter<'_, CHNL1_CFG6_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG6_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 8:31 - Write the bits to specify the data byte number of data to the DMA, the counter eof will be set when the counter approaches."]
    #[inline(always)]
    pub fn chnl1_out_len(&mut self) -> crate::FieldWriter<'_, CHNL1_CFG6_SPEC, 24, u32> {
        <crate::FieldWriter<'_, CHNL1_CFG6_SPEC, 24, u32>>::new(self, 8)
    }
}
#[doc = "`CHNL1_CFG6` register"]
pub struct CHNL1_CFG6_SPEC;
unsafe impl crate::RegisterSpec for CHNL1_CFG6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
