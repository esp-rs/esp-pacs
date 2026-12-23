#[doc = "Register `OUT_PERI_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PERI_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register is used to select peripheral for Tx channel0. 0:lcdcam. 1: gpspi_2. 2: gpspi_3. 3: parl_io. 4: aes. 5: sha. 6~15: Dummy\n\nValue on reset: 63"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERI_SEL {
    #[doc = "0: LCD_CAM."]
    LcdCam  = 0,
    #[doc = "1: GPSPI2."]
    Spi2    = 1,
    #[doc = "2: GPSPI3."]
    Spi3    = 2,
    #[doc = "3: PARL_IO."]
    ParlIo  = 3,
    #[doc = "4: AES."]
    Aes     = 4,
    #[doc = "5: SHA."]
    Sha     = 5,
    #[doc = "6: Dummy peripheral 6 (free for M2M)."]
    Dummy6  = 6,
    #[doc = "7: Dummy peripheral 7 (free for M2M)."]
    Dummy7  = 7,
    #[doc = "8: Dummy peripheral 8 (free for M2M)."]
    Dummy8  = 8,
    #[doc = "9: Dummy peripheral 9 (free for M2M)."]
    Dummy9  = 9,
    #[doc = "10: Dummy peripheral 10 (free for M2M)."]
    Dummy10 = 10,
    #[doc = "11: Dummy peripheral 11 (free for M2M)."]
    Dummy11 = 11,
    #[doc = "12: Dummy peripheral 12 (free for M2M)."]
    Dummy12 = 12,
    #[doc = "13: Dummy peripheral 13 (free for M2M)."]
    Dummy13 = 13,
    #[doc = "14: Dummy peripheral 14 (free for M2M)."]
    Dummy14 = 14,
    #[doc = "15: Dummy peripheral 15 (free for M2M)."]
    Dummy15 = 15,
    #[doc = "63: No peripheral selected."]
    None    = 63,
}
impl From<PERI_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PERI_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PERI_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PERI_SEL {}
impl crate::FieldReader<PERI_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PERI_SEL> {
        match self.bits {
            0 => Some(PERI_SEL::LcdCam),
            1 => Some(PERI_SEL::Spi2),
            2 => Some(PERI_SEL::Spi3),
            3 => Some(PERI_SEL::ParlIo),
            4 => Some(PERI_SEL::Aes),
            5 => Some(PERI_SEL::Sha),
            6 => Some(PERI_SEL::Dummy6),
            7 => Some(PERI_SEL::Dummy7),
            8 => Some(PERI_SEL::Dummy8),
            9 => Some(PERI_SEL::Dummy9),
            10 => Some(PERI_SEL::Dummy10),
            11 => Some(PERI_SEL::Dummy11),
            12 => Some(PERI_SEL::Dummy12),
            13 => Some(PERI_SEL::Dummy13),
            14 => Some(PERI_SEL::Dummy14),
            15 => Some(PERI_SEL::Dummy15),
            63 => Some(PERI_SEL::None),
            _ => None,
        }
    }
    #[doc = "LCD_CAM."]
    #[inline(always)]
    pub fn is_lcd_cam(&self) -> bool {
        *self == PERI_SEL::LcdCam
    }
    #[doc = "GPSPI2."]
    #[inline(always)]
    pub fn is_spi2(&self) -> bool {
        *self == PERI_SEL::Spi2
    }
    #[doc = "GPSPI3."]
    #[inline(always)]
    pub fn is_spi3(&self) -> bool {
        *self == PERI_SEL::Spi3
    }
    #[doc = "PARL_IO."]
    #[inline(always)]
    pub fn is_parl_io(&self) -> bool {
        *self == PERI_SEL::ParlIo
    }
    #[doc = "AES."]
    #[inline(always)]
    pub fn is_aes(&self) -> bool {
        *self == PERI_SEL::Aes
    }
    #[doc = "SHA."]
    #[inline(always)]
    pub fn is_sha(&self) -> bool {
        *self == PERI_SEL::Sha
    }
    #[doc = "Dummy peripheral 6 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy6(&self) -> bool {
        *self == PERI_SEL::Dummy6
    }
    #[doc = "Dummy peripheral 7 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy7(&self) -> bool {
        *self == PERI_SEL::Dummy7
    }
    #[doc = "Dummy peripheral 8 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy8(&self) -> bool {
        *self == PERI_SEL::Dummy8
    }
    #[doc = "Dummy peripheral 9 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy9(&self) -> bool {
        *self == PERI_SEL::Dummy9
    }
    #[doc = "Dummy peripheral 10 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy10(&self) -> bool {
        *self == PERI_SEL::Dummy10
    }
    #[doc = "Dummy peripheral 11 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy11(&self) -> bool {
        *self == PERI_SEL::Dummy11
    }
    #[doc = "Dummy peripheral 12 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy12(&self) -> bool {
        *self == PERI_SEL::Dummy12
    }
    #[doc = "Dummy peripheral 13 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy13(&self) -> bool {
        *self == PERI_SEL::Dummy13
    }
    #[doc = "Dummy peripheral 14 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy14(&self) -> bool {
        *self == PERI_SEL::Dummy14
    }
    #[doc = "Dummy peripheral 15 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy15(&self) -> bool {
        *self == PERI_SEL::Dummy15
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == PERI_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 6, PERI_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "LCD_CAM."]
    #[inline(always)]
    pub fn lcd_cam(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::LcdCam)
    }
    #[doc = "GPSPI2."]
    #[inline(always)]
    pub fn spi2(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Spi2)
    }
    #[doc = "GPSPI3."]
    #[inline(always)]
    pub fn spi3(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Spi3)
    }
    #[doc = "PARL_IO."]
    #[inline(always)]
    pub fn parl_io(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::ParlIo)
    }
    #[doc = "AES."]
    #[inline(always)]
    pub fn aes(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Aes)
    }
    #[doc = "SHA."]
    #[inline(always)]
    pub fn sha(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Sha)
    }
    #[doc = "Dummy peripheral 6 (free for M2M)."]
    #[inline(always)]
    pub fn dummy6(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy6)
    }
    #[doc = "Dummy peripheral 7 (free for M2M)."]
    #[inline(always)]
    pub fn dummy7(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy7)
    }
    #[doc = "Dummy peripheral 8 (free for M2M)."]
    #[inline(always)]
    pub fn dummy8(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy8)
    }
    #[doc = "Dummy peripheral 9 (free for M2M)."]
    #[inline(always)]
    pub fn dummy9(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy9)
    }
    #[doc = "Dummy peripheral 10 (free for M2M)."]
    #[inline(always)]
    pub fn dummy10(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy10)
    }
    #[doc = "Dummy peripheral 11 (free for M2M)."]
    #[inline(always)]
    pub fn dummy11(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy11)
    }
    #[doc = "Dummy peripheral 12 (free for M2M)."]
    #[inline(always)]
    pub fn dummy12(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy12)
    }
    #[doc = "Dummy peripheral 13 (free for M2M)."]
    #[inline(always)]
    pub fn dummy13(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy13)
    }
    #[doc = "Dummy peripheral 14 (free for M2M)."]
    #[inline(always)]
    pub fn dummy14(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy14)
    }
    #[doc = "Dummy peripheral 15 (free for M2M)."]
    #[inline(always)]
    pub fn dummy15(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dummy15)
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - This register is used to select peripheral for Tx channel0. 0:lcdcam. 1: gpspi_2. 2: gpspi_3. 3: parl_io. 4: aes. 5: sha. 6~15: Dummy"]
    #[inline(always)]
    pub fn peri_out_sel(&self) -> crate::FieldReader<PERI_SEL> {
        <crate::FieldReader<PERI_SEL>>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - This register is used to select peripheral for Tx channel0. 0:lcdcam. 1: gpspi_2. 2: gpspi_3. 3: parl_io. 4: aes. 5: sha. 6~15: Dummy"]
    #[inline(always)]
    pub fn peri_out_sel(&mut self) -> crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6, PERI_SEL> {
        <crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6, PERI_SEL>>::new(self, 0)
    }
}
#[doc = "`OUT_PERI_SEL` register"]
pub struct OUT_PERI_SEL_SPEC;
unsafe impl crate::RegisterSpec for OUT_PERI_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
