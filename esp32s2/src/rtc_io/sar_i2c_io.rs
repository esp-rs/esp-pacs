#[doc = "Register `SAR_I2C_IO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_I2C_IO` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Selects a pad the RTC I2C SCL signal connects to. 0: use TOUCH PAD0. 1: use TOUCH PAD2.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SAR_I2C_SCL_SEL {
    #[doc = "0: Use TOUCH_PAD0 as RTC I2C SCL."]
    TouchPad0 = 0,
    #[doc = "1: Use TOUCH_PAD2 as RTC I2C SCL."]
    TouchPad2 = 1,
}
impl From<SAR_I2C_SCL_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SAR_I2C_SCL_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SAR_I2C_SCL_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SAR_I2C_SCL_SEL {}
impl crate::FieldReader<SAR_I2C_SCL_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SAR_I2C_SCL_SEL> {
        match self.bits {
            0 => Some(SAR_I2C_SCL_SEL::TouchPad0),
            1 => Some(SAR_I2C_SCL_SEL::TouchPad2),
            _ => None,
        }
    }
    #[doc = "Use TOUCH_PAD0 as RTC I2C SCL."]
    #[inline(always)]
    pub fn is_touch_pad0(&self) -> bool {
        *self == SAR_I2C_SCL_SEL::TouchPad0
    }
    #[doc = "Use TOUCH_PAD2 as RTC I2C SCL."]
    #[inline(always)]
    pub fn is_touch_pad2(&self) -> bool {
        *self == SAR_I2C_SCL_SEL::TouchPad2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SAR_I2C_SCL_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Use TOUCH_PAD0 as RTC I2C SCL."]
    #[inline(always)]
    pub fn touch_pad0(self) -> &'a mut REG::W {
        self.variant(SAR_I2C_SCL_SEL::TouchPad0)
    }
    #[doc = "Use TOUCH_PAD2 as RTC I2C SCL."]
    #[inline(always)]
    pub fn touch_pad2(self) -> &'a mut REG::W {
        self.variant(SAR_I2C_SCL_SEL::TouchPad2)
    }
}
#[doc = "Selects a pad the RTC I2C SDA signal connects to. 0: use TOUCH PAD1. 1: use TOUCH PAD3.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SAR_I2C_SDA_SEL {
    #[doc = "0: Use TOUCH_PAD1 as RTC I2C SDA."]
    TouchPad1 = 0,
    #[doc = "1: Use TOUCH_PAD3 as RTC I2C SDA."]
    TouchPad3 = 1,
}
impl From<SAR_I2C_SDA_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SAR_I2C_SDA_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SAR_I2C_SDA_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SAR_I2C_SDA_SEL {}
impl crate::FieldReader<SAR_I2C_SDA_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SAR_I2C_SDA_SEL> {
        match self.bits {
            0 => Some(SAR_I2C_SDA_SEL::TouchPad1),
            1 => Some(SAR_I2C_SDA_SEL::TouchPad3),
            _ => None,
        }
    }
    #[doc = "Use TOUCH_PAD1 as RTC I2C SDA."]
    #[inline(always)]
    pub fn is_touch_pad1(&self) -> bool {
        *self == SAR_I2C_SDA_SEL::TouchPad1
    }
    #[doc = "Use TOUCH_PAD3 as RTC I2C SDA."]
    #[inline(always)]
    pub fn is_touch_pad3(&self) -> bool {
        *self == SAR_I2C_SDA_SEL::TouchPad3
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SAR_I2C_SDA_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Use TOUCH_PAD1 as RTC I2C SDA."]
    #[inline(always)]
    pub fn touch_pad1(self) -> &'a mut REG::W {
        self.variant(SAR_I2C_SDA_SEL::TouchPad1)
    }
    #[doc = "Use TOUCH_PAD3 as RTC I2C SDA."]
    #[inline(always)]
    pub fn touch_pad3(self) -> &'a mut REG::W {
        self.variant(SAR_I2C_SDA_SEL::TouchPad3)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 23:27"]
    #[inline(always)]
    pub fn sar_debug_bit_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
    #[doc = "Bits 28:29 - Selects a pad the RTC I2C SCL signal connects to. 0: use TOUCH PAD0. 1: use TOUCH PAD2."]
    #[inline(always)]
    pub fn sar_i2c_scl_sel(&self) -> crate::FieldReader<SAR_I2C_SCL_SEL> {
        <crate::FieldReader<SAR_I2C_SCL_SEL>>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Selects a pad the RTC I2C SDA signal connects to. 0: use TOUCH PAD1. 1: use TOUCH PAD3."]
    #[inline(always)]
    pub fn sar_i2c_sda_sel(&self) -> crate::FieldReader<SAR_I2C_SDA_SEL> {
        <crate::FieldReader<SAR_I2C_SDA_SEL>>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 23:27"]
    #[inline(always)]
    pub fn sar_debug_bit_sel(&mut self) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 5> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 5>>::new(self, 23)
    }
    #[doc = "Bits 28:29 - Selects a pad the RTC I2C SCL signal connects to. 0: use TOUCH PAD0. 1: use TOUCH PAD2."]
    #[inline(always)]
    pub fn sar_i2c_scl_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2, SAR_I2C_SCL_SEL> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2, SAR_I2C_SCL_SEL>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - Selects a pad the RTC I2C SDA signal connects to. 0: use TOUCH PAD1. 1: use TOUCH PAD3."]
    #[inline(always)]
    pub fn sar_i2c_sda_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2, SAR_I2C_SDA_SEL> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2, SAR_I2C_SDA_SEL>>::new(self, 30)
    }
}
#[doc = "`SAR_I2C_IO` register"]
pub struct SAR_I2C_IO_SPEC;
unsafe impl crate::RegisterSpec for SAR_I2C_IO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
