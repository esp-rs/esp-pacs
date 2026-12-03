#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn sys_ver_date(self) -> SYS_VER_DATE {
        unsafe { <SYS_VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn sys_sdmmc_mem_lp_ctrl(self) -> SYS_SDMMC_MEM_LP_CTRL {
        unsafe { <SYS_SDMMC_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn sys_usb_otghs_mem_lp_ctrl(self) -> SYS_USB_OTGHS_MEM_LP_CTRL {
        unsafe { <SYS_USB_OTGHS_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn sys_usb_device_mem_lp_ctrl(self) -> SYS_USB_DEVICE_MEM_LP_CTRL {
        unsafe { <SYS_USB_DEVICE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn sys_gmac_mem_lp_ctrl(self) -> SYS_GMAC_MEM_LP_CTRL {
        unsafe { <SYS_GMAC_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn sys_sprf_mem_aux_ctrl(self) -> SYS_SPRF_MEM_AUX_CTRL {
        unsafe { <SYS_SPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn sys_sdprf_mem_aux_ctrl(self) -> SYS_SDPRF_MEM_AUX_CTRL {
        unsafe { <SYS_SDPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn sys_hp_pad_ulpi_ctrl(self) -> SYS_HP_PAD_ULPI_CTRL {
        unsafe { <SYS_HP_PAD_ULPI_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn sys_usb_clk_ctrl(self) -> SYS_USB_CLK_CTRL {
        unsafe { <SYS_USB_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn sys_usb_otg20_ctrl(self) -> SYS_USB_OTG20_CTRL {
        unsafe { <SYS_USB_OTG20_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn sys_hp_usb_device_ctrl(self) -> SYS_HP_USB_DEVICE_CTRL {
        unsafe { <SYS_HP_USB_DEVICE_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn sys_hp_sdmmc_ctrl(self) -> SYS_HP_SDMMC_CTRL {
        unsafe { <SYS_HP_SDMMC_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn sys_hp_emac_ctrl(self) -> SYS_HP_EMAC_CTRL {
        unsafe { <SYS_HP_EMAC_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn sys_hp_emac_ref_ctrl(self) -> SYS_HP_EMAC_REF_CTRL {
        unsafe { <SYS_HP_EMAC_REF_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn sys_hp_emac_rmii_pad_ctrl(self) -> SYS_HP_EMAC_RMII_PAD_CTRL {
        unsafe { <SYS_HP_EMAC_RMII_PAD_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn sys_hp_emac_rmii_ctrl(self) -> SYS_HP_EMAC_RMII_CTRL {
        unsafe { <SYS_HP_EMAC_RMII_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn sys_hp_emac_rx_ctrl(self) -> SYS_HP_EMAC_RX_CTRL {
        unsafe { <SYS_HP_EMAC_RX_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn sys_hp_emac_tx_ctrl(self) -> SYS_HP_EMAC_TX_CTRL {
        unsafe { <SYS_HP_EMAC_TX_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn sys_hp_emac_ptp_ctrl(self) -> SYS_HP_EMAC_PTP_CTRL {
        unsafe { <SYS_HP_EMAC_PTP_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn sys_cnnt_iomux_ctrl0(self) -> SYS_CNNT_IOMUX_CTRL0 {
        unsafe { <SYS_CNNT_IOMUX_CTRL0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn sys_spram_mem_aux_ctrl(self) -> SYS_SPRAM_MEM_AUX_CTRL {
        unsafe { <SYS_SPRAM_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn sys_gmac_ctrl0(self) -> SYS_GMAC_CTRL0 {
        unsafe { <SYS_GMAC_CTRL0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn sys_gmac_ctrl1(self) -> SYS_GMAC_CTRL1 {
        unsafe { <SYS_GMAC_CTRL1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn sys_gmac_ctrl2(self) -> SYS_GMAC_CTRL2 {
        unsafe { <SYS_GMAC_CTRL2>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
}
#[doc = "Read-write, reset value `0x2025_0926`. Fields: [`R`](sys_ver_date::R), [`W`](sys_ver_date::W)."]
pub type SYS_VER_DATE = crate::Reg<sys_ver_date::SYS_VER_DATE_SPEC>;
#[doc = ""]
pub mod sys_ver_date;
#[doc = "Read-write, reset value `0x0250_7100`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = ""]
pub mod clk_en;
#[doc = "Read-write, reset value `0x06`. Fields: [`R`](sys_sdmmc_mem_lp_ctrl::R), [`W`](sys_sdmmc_mem_lp_ctrl::W)."]
pub type SYS_SDMMC_MEM_LP_CTRL = crate::Reg<sys_sdmmc_mem_lp_ctrl::SYS_SDMMC_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod sys_sdmmc_mem_lp_ctrl;
#[doc = "Read-write, reset value `0x02`. Fields: [`R`](sys_usb_otghs_mem_lp_ctrl::R), [`W`](sys_usb_otghs_mem_lp_ctrl::W)."]
pub type SYS_USB_OTGHS_MEM_LP_CTRL =
    crate::Reg<sys_usb_otghs_mem_lp_ctrl::SYS_USB_OTGHS_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod sys_usb_otghs_mem_lp_ctrl;
#[doc = "Read-write, reset value `0x02`. Fields: [`R`](sys_usb_device_mem_lp_ctrl::R), [`W`](sys_usb_device_mem_lp_ctrl::W)."]
pub type SYS_USB_DEVICE_MEM_LP_CTRL =
    crate::Reg<sys_usb_device_mem_lp_ctrl::SYS_USB_DEVICE_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod sys_usb_device_mem_lp_ctrl;
#[doc = "Read-write, reset value `0x06`. Fields: [`R`](sys_gmac_mem_lp_ctrl::R), [`W`](sys_gmac_mem_lp_ctrl::W)."]
pub type SYS_GMAC_MEM_LP_CTRL = crate::Reg<sys_gmac_mem_lp_ctrl::SYS_GMAC_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod sys_gmac_mem_lp_ctrl;
#[doc = "Read-write, reset value `0x2070`. Fields: [`R`](sys_sprf_mem_aux_ctrl::R), [`W`](sys_sprf_mem_aux_ctrl::W)."]
pub type SYS_SPRF_MEM_AUX_CTRL = crate::Reg<sys_sprf_mem_aux_ctrl::SYS_SPRF_MEM_AUX_CTRL_SPEC>;
#[doc = ""]
pub mod sys_sprf_mem_aux_ctrl;
#[doc = "Read-write, reset value `0x2070`. Fields: [`R`](sys_sdprf_mem_aux_ctrl::R), [`W`](sys_sdprf_mem_aux_ctrl::W)."]
pub type SYS_SDPRF_MEM_AUX_CTRL = crate::Reg<sys_sdprf_mem_aux_ctrl::SYS_SDPRF_MEM_AUX_CTRL_SPEC>;
#[doc = ""]
pub mod sys_sdprf_mem_aux_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_pad_ulpi_ctrl::R), [`W`](sys_hp_pad_ulpi_ctrl::W)."]
pub type SYS_HP_PAD_ULPI_CTRL = crate::Reg<sys_hp_pad_ulpi_ctrl::SYS_HP_PAD_ULPI_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_pad_ulpi_ctrl;
#[doc = "Read-write, reset value `0x2713_0900`. Fields: [`R`](sys_usb_clk_ctrl::R), [`W`](sys_usb_clk_ctrl::W)."]
pub type SYS_USB_CLK_CTRL = crate::Reg<sys_usb_clk_ctrl::SYS_USB_CLK_CTRL_SPEC>;
#[doc = ""]
pub mod sys_usb_clk_ctrl;
#[doc = "Read-write, reset value `0xe080_0000`. Fields: [`R`](sys_usb_otg20_ctrl::R), [`W`](sys_usb_otg20_ctrl::W)."]
pub type SYS_USB_OTG20_CTRL = crate::Reg<sys_usb_otg20_ctrl::SYS_USB_OTG20_CTRL_SPEC>;
#[doc = ""]
pub mod sys_usb_otg20_ctrl;
#[doc = "Read-write, reset value `0x4000_0000`. Fields: [`R`](sys_hp_usb_device_ctrl::R), [`W`](sys_hp_usb_device_ctrl::W)."]
pub type SYS_HP_USB_DEVICE_CTRL = crate::Reg<sys_hp_usb_device_ctrl::SYS_HP_USB_DEVICE_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_usb_device_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_sdmmc_ctrl::R), [`W`](sys_hp_sdmmc_ctrl::W)."]
pub type SYS_HP_SDMMC_CTRL = crate::Reg<sys_hp_sdmmc_ctrl::SYS_HP_SDMMC_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_sdmmc_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_ctrl::R), [`W`](sys_hp_emac_ctrl::W)."]
pub type SYS_HP_EMAC_CTRL = crate::Reg<sys_hp_emac_ctrl::SYS_HP_EMAC_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_ref_ctrl::R), [`W`](sys_hp_emac_ref_ctrl::W)."]
pub type SYS_HP_EMAC_REF_CTRL = crate::Reg<sys_hp_emac_ref_ctrl::SYS_HP_EMAC_REF_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_ref_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_rmii_pad_ctrl::R), [`W`](sys_hp_emac_rmii_pad_ctrl::W)."]
pub type SYS_HP_EMAC_RMII_PAD_CTRL =
    crate::Reg<sys_hp_emac_rmii_pad_ctrl::SYS_HP_EMAC_RMII_PAD_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_rmii_pad_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_rmii_ctrl::R), [`W`](sys_hp_emac_rmii_ctrl::W)."]
pub type SYS_HP_EMAC_RMII_CTRL = crate::Reg<sys_hp_emac_rmii_ctrl::SYS_HP_EMAC_RMII_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_rmii_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_rx_ctrl::R), [`W`](sys_hp_emac_rx_ctrl::W)."]
pub type SYS_HP_EMAC_RX_CTRL = crate::Reg<sys_hp_emac_rx_ctrl::SYS_HP_EMAC_RX_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_rx_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_tx_ctrl::R), [`W`](sys_hp_emac_tx_ctrl::W)."]
pub type SYS_HP_EMAC_TX_CTRL = crate::Reg<sys_hp_emac_tx_ctrl::SYS_HP_EMAC_TX_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_tx_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_hp_emac_ptp_ctrl::R), [`W`](sys_hp_emac_ptp_ctrl::W)."]
pub type SYS_HP_EMAC_PTP_CTRL = crate::Reg<sys_hp_emac_ptp_ctrl::SYS_HP_EMAC_PTP_CTRL_SPEC>;
#[doc = ""]
pub mod sys_hp_emac_ptp_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sys_cnnt_iomux_ctrl0::R), [`W`](sys_cnnt_iomux_ctrl0::W)."]
pub type SYS_CNNT_IOMUX_CTRL0 = crate::Reg<sys_cnnt_iomux_ctrl0::SYS_CNNT_IOMUX_CTRL0_SPEC>;
#[doc = ""]
pub mod sys_cnnt_iomux_ctrl0;
#[doc = "Read-write, reset value `0x2070`. Fields: [`R`](sys_spram_mem_aux_ctrl::R), [`W`](sys_spram_mem_aux_ctrl::W)."]
pub type SYS_SPRAM_MEM_AUX_CTRL = crate::Reg<sys_spram_mem_aux_ctrl::SYS_SPRAM_MEM_AUX_CTRL_SPEC>;
#[doc = ""]
pub mod sys_spram_mem_aux_ctrl;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](sys_gmac_ctrl0::R), [`W`](sys_gmac_ctrl0::W)."]
pub type SYS_GMAC_CTRL0 = crate::Reg<sys_gmac_ctrl0::SYS_GMAC_CTRL0_SPEC>;
#[doc = ""]
pub mod sys_gmac_ctrl0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sys_gmac_ctrl1::R)."]
pub type SYS_GMAC_CTRL1 = crate::Reg<sys_gmac_ctrl1::SYS_GMAC_CTRL1_SPEC>;
#[doc = ""]
pub mod sys_gmac_ctrl1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sys_gmac_ctrl2::R)."]
pub type SYS_GMAC_CTRL2 = crate::Reg<sys_gmac_ctrl2::SYS_GMAC_CTRL2_SPEC>;
#[doc = ""]
pub mod sys_gmac_ctrl2;
