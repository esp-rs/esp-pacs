#[doc = "Register `DATA_OUTPUT_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DATA_OUTPUT_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1:output pdma data 0:output sintx data\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PAD_DATA_SEL {
    #[doc = "0: Output sine wave generator (SINTX) data."]
    Sintx = 0,
    #[doc = "1: Output DMA data."]
    Dma   = 1,
}
impl From<PAD_DATA_SEL> for bool {
    #[inline(always)]
    fn from(variant: PAD_DATA_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PAD_DATA_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_DATA_SEL {
        match self.bits {
            false => PAD_DATA_SEL::Sintx,
            true => PAD_DATA_SEL::Dma,
        }
    }
    #[doc = "Output sine wave generator (SINTX) data."]
    #[inline(always)]
    pub fn is_sintx(&self) -> bool {
        *self == PAD_DATA_SEL::Sintx
    }
    #[doc = "Output DMA data."]
    #[inline(always)]
    pub fn is_dma(&self) -> bool {
        *self == PAD_DATA_SEL::Dma
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PAD_DATA_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Output sine wave generator (SINTX) data."]
    #[inline(always)]
    pub fn sintx(self) -> &'a mut REG::W {
        self.variant(PAD_DATA_SEL::Sintx)
    }
    #[doc = "Output DMA data."]
    #[inline(always)]
    pub fn dma(self) -> &'a mut REG::W {
        self.variant(PAD_DATA_SEL::Dma)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - 1:output pdma data 0:output sintx data"]
    #[inline(always)]
    pub fn pad_0_data_sel(&self) -> crate::BitReader<PAD_DATA_SEL> {
        <crate::BitReader<PAD_DATA_SEL>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1:output pdma data 0:output sintx data"]
    #[inline(always)]
    pub fn pad_1_data_sel(&self) -> crate::BitReader<PAD_DATA_SEL> {
        <crate::BitReader<PAD_DATA_SEL>>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:output pdma data 0:output sintx data"]
    #[inline(always)]
    pub fn pad_0_data_sel(&mut self) -> crate::BitWriter<'_, DATA_OUTPUT_CFG_SPEC, PAD_DATA_SEL> {
        <crate::BitWriter<'_, DATA_OUTPUT_CFG_SPEC, PAD_DATA_SEL>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1:output pdma data 0:output sintx data"]
    #[inline(always)]
    pub fn pad_1_data_sel(&mut self) -> crate::BitWriter<'_, DATA_OUTPUT_CFG_SPEC, PAD_DATA_SEL> {
        <crate::BitWriter<'_, DATA_OUTPUT_CFG_SPEC, PAD_DATA_SEL>>::new(self, 1)
    }
}
#[doc = "`DATA_OUTPUT_CFG` register"]
pub struct DATA_OUTPUT_CFG_SPEC;
unsafe impl crate::RegisterSpec for DATA_OUTPUT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
