#[doc = "Register `SAR_TOUCH_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TOUCH_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "3: smooth data 2: baseline 1,0: raw_data\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SAR_TOUCH_DATA_SEL {
    #[doc = "0: Raw touch data."]
    Raw       = 0,
    #[doc = "2: Benchmark data."]
    Benchmark = 2,
    #[doc = "3: Smooth (filtered) data."]
    Smooth    = 3,
}
impl From<SAR_TOUCH_DATA_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SAR_TOUCH_DATA_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SAR_TOUCH_DATA_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SAR_TOUCH_DATA_SEL {}
impl crate::FieldReader<SAR_TOUCH_DATA_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SAR_TOUCH_DATA_SEL> {
        match self.bits {
            0 => Some(SAR_TOUCH_DATA_SEL::Raw),
            2 => Some(SAR_TOUCH_DATA_SEL::Benchmark),
            3 => Some(SAR_TOUCH_DATA_SEL::Smooth),
            _ => None,
        }
    }
    #[doc = "Raw touch data."]
    #[inline(always)]
    pub fn is_raw(&self) -> bool {
        *self == SAR_TOUCH_DATA_SEL::Raw
    }
    #[doc = "Benchmark data."]
    #[inline(always)]
    pub fn is_benchmark(&self) -> bool {
        *self == SAR_TOUCH_DATA_SEL::Benchmark
    }
    #[doc = "Smooth (filtered) data."]
    #[inline(always)]
    pub fn is_smooth(&self) -> bool {
        *self == SAR_TOUCH_DATA_SEL::Smooth
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SAR_TOUCH_DATA_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Raw touch data."]
    #[inline(always)]
    pub fn raw(self) -> &'a mut REG::W {
        self.variant(SAR_TOUCH_DATA_SEL::Raw)
    }
    #[doc = "Benchmark data."]
    #[inline(always)]
    pub fn benchmark(self) -> &'a mut REG::W {
        self.variant(SAR_TOUCH_DATA_SEL::Benchmark)
    }
    #[doc = "Smooth (filtered) data."]
    #[inline(always)]
    pub fn smooth(self) -> &'a mut REG::W {
        self.variant(SAR_TOUCH_DATA_SEL::Smooth)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:14 - touch controller output enable"]
    #[inline(always)]
    pub fn sar_touch_outen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:17 - 3: smooth data 2: baseline 1,0: raw_data"]
    #[inline(always)]
    pub fn sar_touch_data_sel(&self) -> crate::FieldReader<SAR_TOUCH_DATA_SEL> {
        <crate::FieldReader<SAR_TOUCH_DATA_SEL>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - touch_denoise_done"]
    #[inline(always)]
    pub fn sar_touch_denoise_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - touch_unit_done"]
    #[inline(always)]
    pub fn sar_touch_unit_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:23 - indicate which pad is approach pad2"]
    #[inline(always)]
    pub fn sar_touch_approach_pad2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - indicate which pad is approach pad1"]
    #[inline(always)]
    pub fn sar_touch_approach_pad1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - indicate which pad is approach pad0"]
    #[inline(always)]
    pub fn sar_touch_approach_pad0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:14 - touch controller output enable"]
    #[inline(always)]
    pub fn sar_touch_outen(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 15, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bit 15 - clear all touch active status"]
    #[inline(always)]
    pub fn sar_touch_status_clr(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CONF_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:17 - 3: smooth data 2: baseline 1,0: raw_data"]
    #[inline(always)]
    pub fn sar_touch_data_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 2, SAR_TOUCH_DATA_SEL> {
        <crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 2, SAR_TOUCH_DATA_SEL>>::new(self, 16)
    }
    #[doc = "Bits 20:23 - indicate which pad is approach pad2"]
    #[inline(always)]
    pub fn sar_touch_approach_pad2(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27 - indicate which pad is approach pad1"]
    #[inline(always)]
    pub fn sar_touch_approach_pad1(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31 - indicate which pad is approach pad0"]
    #[inline(always)]
    pub fn sar_touch_approach_pad0(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_TOUCH_CONF_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`SAR_TOUCH_CONF` register"]
pub struct SAR_TOUCH_CONF_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xfff0_7fff;
}
