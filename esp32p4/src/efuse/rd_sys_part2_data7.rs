#[doc = "Register `RD_SYS_PART2_DATA7` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Use to configure charge pump voltage gain"]
    #[inline(always)]
    pub fn pump_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - Enable usb device exchange pins of D+ and D-."]
    #[inline(always)]
    pub fn usb_device_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enable usb otg11 exchange pins of D+ and D-."]
    #[inline(always)]
    pub fn usb_otg11_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - usb intphy of usb device single-end input high threshold, 1.76V to 2V. step by 80mV."]
    #[inline(always)]
    pub fn usb_device_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - usb intphy of usb otg11 single-end input high threshold, 1.76V to 2V. step by 80mV."]
    #[inline(always)]
    pub fn usb_otg11_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - usb intphy of usb device single-end input low threshold, 0.8V to 1.04V. step by 80mV."]
    #[inline(always)]
    pub fn usb_device_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - usb intphy of usb otg11 single-end input low threshold, 0.8V to 1.04V. step by 80mV."]
    #[inline(always)]
    pub fn usb_otg11_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
}
#[doc = "`RD_SYS_PART2_DATA7` register"]
pub struct RD_SYS_PART2_DATA7_SPEC;
unsafe impl crate::RegisterSpec for RD_SYS_PART2_DATA7_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
