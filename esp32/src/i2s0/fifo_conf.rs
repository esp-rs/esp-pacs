#[doc = "Register `FIFO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFO_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FIFO_MODE {
    #[doc = "0: 16-bit dual-channel data."]
    Dual16bit   = 0,
    #[doc = "1: 16-bit single-channel data."]
    Single16bit = 1,
    #[doc = "2: 32-bit dual-channel data."]
    Dual32bit   = 2,
    #[doc = "3: 32-bit single-channel data."]
    Single32bit = 3,
}
impl From<FIFO_MODE> for u8 {
    #[inline(always)]
    fn from(variant: FIFO_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FIFO_MODE {
    type Ux = u8;
}
impl crate::IsEnum for FIFO_MODE {}
impl crate::FieldReader<FIFO_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FIFO_MODE> {
        match self.bits {
            0 => Some(FIFO_MODE::Dual16bit),
            1 => Some(FIFO_MODE::Single16bit),
            2 => Some(FIFO_MODE::Dual32bit),
            3 => Some(FIFO_MODE::Single32bit),
            _ => None,
        }
    }
    #[doc = "16-bit dual-channel data."]
    #[inline(always)]
    pub fn is_dual16bit(&self) -> bool {
        *self == FIFO_MODE::Dual16bit
    }
    #[doc = "16-bit single-channel data."]
    #[inline(always)]
    pub fn is_single16bit(&self) -> bool {
        *self == FIFO_MODE::Single16bit
    }
    #[doc = "32-bit dual-channel data."]
    #[inline(always)]
    pub fn is_dual32bit(&self) -> bool {
        *self == FIFO_MODE::Dual32bit
    }
    #[doc = "32-bit single-channel data."]
    #[inline(always)]
    pub fn is_single32bit(&self) -> bool {
        *self == FIFO_MODE::Single32bit
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, FIFO_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-bit dual-channel data."]
    #[inline(always)]
    pub fn dual16bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MODE::Dual16bit)
    }
    #[doc = "16-bit single-channel data."]
    #[inline(always)]
    pub fn single16bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MODE::Single16bit)
    }
    #[doc = "32-bit dual-channel data."]
    #[inline(always)]
    pub fn dual32bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MODE::Dual32bit)
    }
    #[doc = "32-bit single-channel data."]
    #[inline(always)]
    pub fn single32bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MODE::Single32bit)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn rx_data_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn tx_data_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dscr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15"]
    #[inline(always)]
    pub fn tx_fifo_mod(&self) -> crate::FieldReader<FIFO_MODE> {
        <crate::FieldReader<FIFO_MODE>>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn rx_fifo_mod(&self) -> crate::FieldReader<FIFO_MODE> {
        <crate::FieldReader<FIFO_MODE>>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tx_fifo_mod_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn rx_fifo_mod_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn rx_data_num(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn tx_data_num(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dscr_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:15"]
    #[inline(always)]
    pub fn tx_fifo_mod(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MODE> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MODE>>::new(self, 13)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn rx_fifo_mod(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MODE> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MODE>>::new(self, 16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tx_fifo_mod_force_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn rx_fifo_mod_force_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 20)
    }
}
#[doc = "`FIFO_CONF` register"]
pub struct FIFO_CONF_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1820;
}
